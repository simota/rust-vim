use super::Line;

fn declared_width(byte: u8) -> usize {
    match byte {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        0xf8..=0xfb => 5,
        0xfc..=0xfd => 6,
        _ => 1,
    }
}

fn joins(previous: u32, next: u32) -> bool {
    char::from_u32(next).is_some_and(crate::is_composing)
        || (previous == 0x644 && matches!(next, 0x622 | 0x623 | 0x625 | 0x627))
}

impl Line<'_> {
    /// Nativeが保持したscalar途中のcursorは、画面の次の単位へ写す。
    pub fn display_boundary(self, at: usize) -> usize {
        let floor = self.floor_boundary(at);
        if at != floor && self.editing_floor_boundary(at) == at {
            self.next_boundary(floor).unwrap_or(floor)
        } else {
            floor
        }
    }

    /// 合成文字を含めないNative文字値と、その次のstorage byte位置。
    pub fn native_character(self, at: usize) -> Option<(u32, usize)> {
        if at >= self.len_bytes() || !self.source_position(at) {
            return None;
        }
        let (value, end, _) = self.source_character(at);
        Some((value, end))
    }

    pub fn native_byte_at(self, at: usize) -> Option<u8> {
        (at < self.len_bytes() && self.source_position(at)).then(|| self.source_byte(at))
    }

    pub fn native_byte_before(self, at: usize) -> Option<(usize, u8)> {
        if !self.source_position(at) {
            return None;
        }
        let previous = self.source_previous(at)?;
        Some((previous, self.source_byte(previous)))
    }

    fn source_byte(self, at: usize) -> u8 {
        if at >= self.len_bytes() {
            return 0;
        }
        self.raw_byte_at(at).unwrap_or_else(|| {
            let byte = self.slice.byte(at);
            // Vim keeps an embedded file NUL as LF inside a buffer line.
            if byte == 0 { 10 } else { byte }
        })
    }

    fn source_next(self, at: usize) -> usize {
        at + if self.raw_byte_at(at).is_some() { 2 } else { 1 }
    }

    fn source_previous(self, at: usize) -> Option<usize> {
        let previous = at.checked_sub(1)?;
        Some(
            if previous > 0 && self.raw_byte_at(previous - 1).is_some() {
                previous - 1
            } else {
                previous
            },
        )
    }

    fn source_position(self, at: usize) -> bool {
        at <= self.len_bytes() && (at == 0 || self.raw_byte_at(at - 1).is_none())
    }

    fn source_character(self, at: usize) -> (u32, usize, bool) {
        let first = self.source_byte(at);
        let width = declared_width(first);
        let mut end = self.source_next(at);
        if width == 1 {
            return (u32::from(first), end, first < 0x80);
        }
        let mut value = u32::from(first & (0x7f >> width));
        for _ in 1..width {
            let byte = self.source_byte(end);
            if byte & 0xc0 != 0x80 {
                return (u32::from(first), self.source_next(at), false);
            }
            value = (value << 6) | u32::from(byte & 0x3f);
            end = self.source_next(end);
        }
        (value, end, true)
    }

    fn malformed_raw_byte(self, at: usize) -> bool {
        if self.raw_byte_at(at).is_none() {
            return false;
        }
        let mut head = at;
        while self.source_byte(head) & 0xc0 == 0x80 {
            let Some(previous) = self.source_previous(head) else {
                break;
            };
            head = previous;
        }
        let (_, end, valid) = self.source_character(head);
        !valid || end <= at
    }

    /// 通常の書記素契約を保ち、不正な原byteだけNativeの前進単位へ切り替える。
    pub fn editing_next_boundary(self, at: usize) -> Option<usize> {
        if !self.is_char_boundary(at) || self.malformed_raw_byte(at) {
            self.native_next_byte(at)
        } else {
            self.next_boundary(at)
        }
    }

    pub fn editing_previous_boundary(self, at: usize) -> Option<usize> {
        let previous = self.source_previous(at)?;
        let (head, malformed) = self.native_head_with_origin(previous)?;
        if malformed {
            Some(head)
        } else {
            self.previous_boundary(at)
        }
    }

    pub fn editing_floor_boundary(self, at: usize) -> usize {
        let at = at.min(self.len_bytes());
        match self.native_head_with_origin(at) {
            Some((head, true)) => head,
            _ => self.floor_boundary(at),
        }
    }

    /// 原byteの文字単位で前進する。カーソルのhead補正は別に行う。
    pub fn native_next_byte(self, at: usize) -> Option<usize> {
        if at >= self.len_bytes() || !self.source_position(at) {
            return None;
        }
        let (mut previous, mut end, valid) = self.source_character(at);
        if !valid {
            return Some(end);
        }
        while end < self.len_bytes() && self.source_byte(end) >= 0x80 {
            let (next, after, valid) = self.source_character(end);
            if !valid || !joins(previous, next) {
                break;
            }
            previous = next;
            end = after;
        }
        Some(end)
    }

    /// utf_head_off相当。違法な宣言長では、要求された途中byteを保つ。
    pub fn native_head(self, at: usize) -> Option<usize> {
        self.native_head_with_origin(at).map(|(head, _)| head)
    }

    fn native_head_with_origin(self, at: usize) -> Option<(usize, bool)> {
        if !self.source_position(at) {
            return None;
        }
        if self.source_byte(at) < 0x80 {
            return Some((at, false));
        }
        let mut point = at;
        let mut distance = 0;
        let mut malformed = self.malformed_raw_byte(at);
        loop {
            let mut end = point;
            let mut width = 1;
            while self.source_byte(self.source_next(end)) & 0xc0 == 0x80 {
                end = self.source_next(end);
                width += 1;
            }
            while self.source_byte(point) & 0xc0 == 0x80 {
                malformed |= self.malformed_raw_byte(point);
                let Some(previous) = self.source_previous(point) else {
                    break;
                };
                point = previous;
                width += 1;
                distance += 1;
            }
            malformed |= self.malformed_raw_byte(point);
            let declared = declared_width(self.source_byte(point));
            if declared != width && declared != distance + 1 {
                return Some((at, malformed));
            }
            let Some(previous) = self.source_previous(point) else {
                return Some((point, malformed));
            };
            let mut head = previous;
            while self.source_byte(head) & 0xc0 == 0x80 {
                let Some(previous) = self.source_previous(head) else {
                    break;
                };
                head = previous;
            }
            if !joins(
                self.source_character(head).0,
                self.source_character(point).0,
            ) {
                return Some((point, malformed));
            }
            point = previous;
            distance += 1;
        }
    }

    /// 原byteを一つ戻してから、Nativeのhead補正を行う。
    pub fn native_previous_byte(self, at: usize) -> Option<usize> {
        if !self.source_position(at) {
            return None;
        }
        self.native_head(self.source_previous(at)?)
    }
}
