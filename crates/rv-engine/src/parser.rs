use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterName(char);
impl RegisterName {
    pub fn new(name: char) -> Option<Self> {
        (name.is_ascii_alphanumeric() || "\"-+*.:%#/_".contains(name)).then_some(Self(name))
    }
    pub fn as_char(self) -> char {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    SpaceRight,
    Up,
    Down,
    LineStart,
    Column,
    FirstNonBlank,
    LineEnd,
    FirstLine,
    LastLine,
    LastLineEnd,
    WordForward,
    WordForwardBig,
    WordBack,
    WordBackBig,
    WordEnd,
    Mark { name: char, linewise: bool },
    SearchRepeat { reverse: bool },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Delete,
    Change,
    Yank,
    Lowercase,
    Uppercase,
    SwapCase,
}
impl Operator {
    pub(super) fn is_case(self) -> bool {
        matches!(self, Self::Lowercase | Self::Uppercase | Self::SwapCase)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextObject {
    InnerWord,
    AroundWord,
    InnerQuote,
    AroundQuote,
    InnerParen,
    AroundParen,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Motion(Motion),
    TextObject(TextObject),
    Line,
    RepeatSubstitute { force: Option<MotionForce> },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionForce {
    Character,
    Line,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertEntry {
    Insert,
    Append,
    FirstNonBlank,
    End,
    OpenBelow,
    OpenAbove,
}
impl InsertEntry {
    pub(crate) fn key(self) -> char {
        match self {
            Self::Insert => 'i',
            Self::Append => 'a',
            Self::FirstNonBlank => 'I',
            Self::End => 'A',
            Self::OpenBelow => 'o',
            Self::OpenAbove => 'O',
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Move {
        motion: Motion,
        count: Option<u32>,
    },
    JumpHistory {
        forward: bool,
        count: Option<u32>,
    },
    FocusWindow {
        focus: crate::WindowFocus,
        count: Option<u32>,
    },
    Operate {
        op: Operator,
        target: Target,
        register: Option<RegisterName>,
        count: Option<u32>,
    },
    DeleteChar {
        register: Option<RegisterName>,
        count: Option<u32>,
    },
    EnterInsert {
        entry: InsertEntry,
        count: Option<u32>,
    },
    SwapCase {
        count: Option<u32>,
    },
    Join {
        spaces: bool,
        count: Option<u32>,
    },
    LowercaseVisual {
        count: Option<u32>,
    },
    Undo {
        count: Option<u32>,
    },
    HalfPageDown {
        count: Option<u32>,
    },
    HalfPageUp {
        count: Option<u32>,
    },
    Redo {
        count: Option<u32>,
    },
    EarlierChange {
        count: Option<u32>,
    },
    LaterChange {
        count: Option<u32>,
    },
    Replace {
        replacement: rv_core::NativeCodepoint,
        count: Option<u32>,
    },
    StartEx,
    StartSearch {
        forward: bool,
        op: Option<Operator>,
        register: Option<RegisterName>,
        count: Option<u32>,
    },
    Record,
    SetMark {
        name: char,
    },
    SelectVisualObject {
        object: TextObject,
        count: Option<u32>,
    },
    EnterVisual {
        linewise: bool,
        count: Option<u32>,
    },
    OperateVisual {
        op: Operator,
        register: Option<RegisterName>,
        count: Option<u32>,
    },
    ExecuteRegister {
        register: char,
        count: Option<u32>,
    },
    NextLine {
        count: Option<u32>,
    },
    Put {
        before: bool,
        register: Option<RegisterName>,
        count: Option<u32>,
    },
    Repeat {
        count: Option<u32>,
    },
    RepeatSubstitute {
        count: Option<u32>,
    },
    RepeatSubstituteAll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parse {
    NeedMore,
    Invalid,
    Done(Command),
}
#[derive(Default)]
enum Prefix {
    #[default]
    None,
    Register,
    Execute,
    Mark(bool),
    SetMark,
    Replace,
    Bracket,
    Window,
    G,
    Object(bool),
}
#[derive(Default)]
pub struct Parser {
    register: Option<RegisterName>,
    register_count: Option<u32>,
    before: Option<u32>,
    after: Option<u32>,
    operator: Option<Operator>,
    motion_force: Option<MotionForce>,
    prefix: Prefix,
}
impl Parser {
    pub(super) fn is_idle(&self) -> bool {
        self.register.is_none()
            && self.count().is_none()
            && self.operator.is_none()
            && matches!(self.prefix, Prefix::None)
    }
    pub(super) fn mapping_allowed(&self) -> bool {
        matches!(self.prefix, Prefix::None)
    }
    pub(super) fn waiting_for_command_character(&self) -> bool {
        !matches!(self.prefix, Prefix::None)
    }

    pub(super) fn operator_pending(&self) -> bool {
        self.operator.is_some()
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn push(&mut self, key: Key) -> Parse {
        self.push_mode(key, false)
    }
    pub(super) fn push_visual(&mut self, key: Key) -> Parse {
        self.push_mode(key, true)
    }
    fn push_mode(&mut self, key: Key, visual: bool) -> Parse {
        let result = self.advance(key, visual);
        if result != Parse::NeedMore {
            self.reset();
        }
        result
    }
    fn window_key(&mut self, key: Key) -> Parse {
        let focus = match key {
            Key::Left => Some(crate::WindowFocus::Left),
            Key::Right => Some(crate::WindowFocus::Right),
            Key::Up => Some(crate::WindowFocus::Up),
            Key::Down => Some(crate::WindowFocus::Down),
            Key::Backspace => Some(crate::WindowFocus::Left),
            Key::Char(c) if c.is_ascii_digit() && (c != '0' || self.after.is_some()) => {
                self.after = Some(
                    self.after
                        .unwrap_or(0)
                        .saturating_mul(10)
                        .saturating_add(c.to_digit(10).unwrap())
                        .min(999_999_999),
                );
                return Parse::NeedMore;
            }
            Key::Control(c) if c.is_ascii_alphabetic() => {
                crate::WindowFocus::from_key((c as u8 & 31) as char)
            }
            Key::Char(c) => crate::WindowFocus::from_key(c),
            _ => None,
        };
        focus.map_or(Parse::Invalid, |focus| {
            Parse::Done(Command::FocusWindow {
                focus,
                count: self.count(),
            })
        })
    }

    fn count(&self) -> Option<u32> {
        let factors = [self.register_count, self.before, self.after];
        if factors.iter().all(Option::is_none) {
            None
        } else {
            Some(factors.into_iter().flatten().fold(1u32, |count, factor| {
                count.saturating_mul(factor).min(999_999_999)
            }))
        }
    }
    fn target(&self, target: Target) -> Parse {
        if self.motion_force.is_some() && !matches!(target, Target::RepeatSubstitute { .. }) {
            return Parse::Invalid;
        }
        if let Some(op) = self.operator {
            Parse::Done(Command::Operate {
                op,
                target,
                register: self.register,
                count: self.count(),
            })
        } else if let Target::Motion(motion) = target {
            Parse::Done(Command::Move {
                motion,
                count: self.count(),
            })
        } else {
            Parse::Invalid
        }
    }
    fn advance(&mut self, key: Key, visual: bool) -> Parse {
        if matches!(self.prefix, Prefix::Window) {
            return self.window_key(key);
        }
        if let Key::Native(replacement) = key {
            return if matches!(self.prefix, Prefix::Replace) {
                self.prefix = Prefix::None;
                Parse::Done(Command::Replace {
                    replacement,
                    count: self.count(),
                })
            } else {
                Parse::Invalid
            };
        }
        let c = match key {
            Key::Left | Key::Right | Key::Up | Key::Down if matches!(self.prefix, Prefix::None) => {
                return self.target(Target::Motion(match key {
                    Key::Left => Motion::Left,
                    Key::Right => Motion::Right,
                    Key::Up => Motion::Up,
                    Key::Down => Motion::Down,
                    _ => unreachable!(),
                }));
            }
            Key::Special { .. } if matches!(self.prefix, Prefix::None) => {
                if let Some((forward, big)) = key.horizontal_word() {
                    return self.target(Target::Motion(match (forward, big) {
                        (false, false) => Motion::WordBack,
                        (false, true) => Motion::WordBackBig,
                        (true, false) => Motion::WordForward,
                        (true, true) => Motion::WordForwardBig,
                    }));
                }
                let Some(edge) = key.line_edge() else {
                    return Parse::Invalid;
                };
                let jump = edge.control || edge.modifiers & 4 != 0;
                let motion = match (edge.end, jump) {
                    (false, false) => Motion::LineStart,
                    (true, false) => Motion::LineEnd,
                    (false, true) => Motion::FirstLine,
                    (true, true) => Motion::LastLineEnd,
                };
                return self.target(Target::Motion(motion));
            }
            Key::Modified {
                character: ' ',
                modifiers,
            } if modifiers & 6 != 0 && matches!(self.prefix, Prefix::None) => {
                return self.target(Target::Motion(if modifiers & 4 != 0 {
                    Motion::WordForwardBig
                } else {
                    Motion::WordForward
                }));
            }
            Key::Control(' ') if matches!(self.prefix, Prefix::None) => {
                return self.target(Target::Motion(Motion::WordForwardBig));
            }
            Key::Enter => '\r',
            Key::Control('w' | 'W') => '\x17',
            Key::Char(c) | Key::Control(c) | Key::Modified { character: c, .. } => c,
            Key::Alt(c) if !c.is_ascii() => c,
            _ => return Parse::Invalid,
        };
        match std::mem::take(&mut self.prefix) {
            Prefix::Bracket | Prefix::Window => return Parse::Invalid,
            Prefix::Replace => {
                return Parse::Done(Command::Replace {
                    replacement: c.into(),
                    count: self.count(),
                });
            }
            Prefix::SetMark => {
                return if c.is_ascii_alphanumeric() || "[]<>\"'`".contains(c) {
                    Parse::Done(Command::SetMark { name: c })
                } else {
                    Parse::Invalid
                };
            }
            Prefix::Mark(linewise) => {
                return if c.is_ascii_alphanumeric() || "[]<>.^\"'`".contains(c) {
                    self.target(Target::Motion(Motion::Mark { name: c, linewise }))
                } else {
                    Parse::Invalid
                };
            }
            Prefix::Execute => {
                return if c == '@' || RegisterName::new(c).is_some() {
                    Parse::Done(Command::ExecuteRegister {
                        register: c,
                        count: self.count(),
                    })
                } else {
                    Parse::Invalid
                };
            }
            Prefix::Register => {
                self.register = RegisterName::new(c);
                return if self.register.is_some() {
                    Parse::NeedMore
                } else {
                    Parse::Invalid
                };
            }
            Prefix::G => {
                return if c == 'g' {
                    self.target(Target::Motion(Motion::FirstLine))
                } else if c == '&' {
                    if self.operator.is_some() {
                        self.target(Target::RepeatSubstitute {
                            force: self.motion_force,
                        })
                    } else {
                        Parse::Done(Command::RepeatSubstituteAll)
                    }
                } else if !visual && matches!(c, 'u' | 'U' | '~') {
                    let op = match c {
                        'u' => Operator::Lowercase,
                        'U' => Operator::Uppercase,
                        _ => Operator::SwapCase,
                    };
                    if self.operator == Some(op) {
                        self.target(Target::Line)
                    } else if self.operator.is_none() {
                        self.operator = Some(op);
                        Parse::NeedMore
                    } else {
                        Parse::Invalid
                    }
                } else if c == 'J' && !visual && self.operator.is_none() {
                    Parse::Done(Command::Join {
                        spaces: false,
                        count: self.count(),
                    })
                } else if !visual && self.operator.is_none() && matches!(c, '-' | '+') {
                    Parse::Done(if c == '-' {
                        Command::EarlierChange {
                            count: self.count(),
                        }
                    } else {
                        Command::LaterChange {
                            count: self.count(),
                        }
                    })
                } else {
                    Parse::Invalid
                };
            }
            Prefix::Object(around) => {
                let object = match (around, c) {
                    (false, 'w') => TextObject::InnerWord,
                    (true, 'w') => TextObject::AroundWord,
                    (false, '"') => TextObject::InnerQuote,
                    (true, '"') => TextObject::AroundQuote,
                    (false, '(' | ')') => TextObject::InnerParen,
                    (true, '(' | ')') => TextObject::AroundParen,
                    _ => return Parse::Invalid,
                };
                return if visual {
                    Parse::Done(Command::SelectVisualObject {
                        object,
                        count: self.count(),
                    })
                } else {
                    self.target(Target::TextObject(object))
                };
            }
            Prefix::None => {}
        }
        let count = if self.operator.is_some() {
            &mut self.after
        } else {
            &mut self.before
        };
        if c.is_ascii_digit() && (c != '0' || count.is_some()) {
            *count = Some(
                (count
                    .unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(c.to_digit(10).unwrap()))
                .min(999_999_999),
            );
            return Parse::NeedMore;
        }
        if c == '"' && self.operator.is_none() && self.register.is_none() {
            self.register_count = self.before.take();
            self.prefix = Prefix::Register;
            return Parse::NeedMore;
        }
        if matches!(c, '\'' | '`') {
            self.prefix = Prefix::Mark(c == '\'');
            return Parse::NeedMore;
        }
        if c == 'r' && !visual && self.operator.is_none() {
            self.prefix = Prefix::Replace;
            return Parse::NeedMore;
        }
        if c == 'm' && self.operator.is_none() {
            self.prefix = Prefix::SetMark;
            return Parse::NeedMore;
        }
        if c == '@' && !visual && self.operator.is_none() {
            self.prefix = Prefix::Execute;
            return Parse::NeedMore;
        }
        if c == '\n' {
            return self.target(Target::Motion(Motion::Down));
        }
        if c == '\r' {
            return if self.operator.is_some() {
                self.target(Target::Motion(Motion::Down))
            } else {
                Parse::Done(Command::NextLine {
                    count: self.count(),
                })
            };
        }
        if c == '\x17' && self.operator.is_none() {
            self.prefix = Prefix::Window;
            return Parse::NeedMore;
        }
        if c == 'g' {
            self.prefix = Prefix::G;
            return Parse::NeedMore;
        }
        if matches!(c, '[' | ']') {
            self.prefix = Prefix::Bracket;
            return Parse::NeedMore;
        }
        if self.operator.is_some() && matches!(c, 'v' | 'V') {
            self.motion_force = Some(if c == 'V' {
                MotionForce::Line
            } else {
                MotionForce::Character
            });
            return Parse::NeedMore;
        }
        if (self.operator.is_some() || visual) && matches!(c, 'i' | 'a') {
            self.prefix = Prefix::Object(c == 'a');
            return Parse::NeedMore;
        }
        if matches!(c, 'D' | 'C' | 'S') && !visual && self.operator.is_none() {
            return Parse::Done(Command::Operate {
                op: if c == 'D' {
                    Operator::Delete
                } else {
                    Operator::Change
                },
                target: if c == 'S' {
                    Target::Line
                } else {
                    Target::Motion(Motion::LineEnd)
                },
                register: self.register,
                count: self.count(),
            });
        }
        if self.operator.is_some_and(|op| {
            matches!(
                (op, c),
                (Operator::Lowercase, 'u') | (Operator::Uppercase, 'U') | (Operator::SwapCase, '~')
            )
        }) {
            return self.target(Target::Line);
        }
        if let Some(op) = match c {
            'd' => Some(Operator::Delete),
            'x' if visual => Some(Operator::Delete),
            'c' => Some(Operator::Change),
            'y' => Some(Operator::Yank),
            _ => None,
        } {
            if visual {
                return Parse::Done(Command::OperateVisual {
                    op,
                    register: self.register,
                    count: self.count(),
                });
            }
            return match self.operator {
                None => {
                    self.operator = Some(op);
                    Parse::NeedMore
                }
                Some(current) if current == op => self.target(Target::Line),
                _ => Parse::Invalid,
            };
        }
        if matches!(c, '/' | '?') {
            if self.motion_force.is_some() {
                return Parse::Invalid;
            }
            return Parse::Done(Command::StartSearch {
                forward: c == '/',
                op: self.operator,
                register: self.register,
                count: self.count(),
            });
        }
        if matches!(c, '\x0f' | '\t') && self.operator.is_none() {
            return Parse::Done(Command::JumpHistory {
                forward: c == '\t',
                count: self.count(),
            });
        }
        let motion = match c {
            'h' => Some(Motion::Left),
            'l' => Some(Motion::Right),
            ' ' => Some(Motion::SpaceRight),
            'j' => Some(Motion::Down),
            'k' => Some(Motion::Up),
            '0' => Some(Motion::LineStart),
            '|' => Some(Motion::Column),
            '^' => Some(Motion::FirstNonBlank),
            '$' => Some(Motion::LineEnd),
            'G' => Some(Motion::LastLine),
            'w' => Some(Motion::WordForward),
            'W' => Some(Motion::WordForwardBig),
            'b' => Some(Motion::WordBack),
            'B' => Some(Motion::WordBackBig),
            'e' => Some(Motion::WordEnd),
            'n' | 'N' => Some(Motion::SearchRepeat { reverse: c == 'N' }),
            _ => None,
        };
        if let Some(motion) = motion {
            return self.target(Target::Motion(motion));
        }
        if self.operator.is_some() {
            return Parse::Invalid;
        }
        let count = self.count();
        if visual {
            if c == ':' {
                return Parse::Done(Command::StartEx);
            }
            if c == 'u' {
                return Parse::Done(Command::LowercaseVisual { count });
            }
            return if matches!(c, 'v' | 'V') {
                Parse::Done(Command::EnterVisual {
                    linewise: c == 'V',
                    count,
                })
            } else {
                Parse::Invalid
            };
        }
        let register = self.register;
        let command = match c {
            'v' | 'V' => Command::EnterVisual {
                linewise: c == 'V',
                count,
            },
            'q' => Command::Record,
            's' => Command::Operate {
                op: Operator::Change,
                target: Target::Motion(Motion::Right),
                register,
                count,
            },
            'x' => Command::DeleteChar { register, count },
            '~' => Command::SwapCase { count },
            'J' => Command::Join {
                spaces: true,
                count,
            },
            'Y' => Command::Operate {
                op: Operator::Yank,
                target: Target::Line,
                register,
                count,
            },
            'X' => Command::Operate {
                op: Operator::Delete,
                target: Target::Motion(Motion::Left),
                register,
                count,
            },
            'p' | 'P' => Command::Put {
                before: c == 'P',
                register,
                count,
            },
            '.' => Command::Repeat { count },
            '&' => Command::RepeatSubstitute { count },
            'u' => Command::Undo { count },
            '\u{12}' => Command::Redo { count },
            '\x04' => Command::HalfPageDown { count },
            '\x15' => Command::HalfPageUp { count },
            ':' => Command::StartEx,
            'i' | 'a' | 'I' | 'A' | 'o' | 'O' => Command::EnterInsert {
                entry: match c {
                    'i' => InsertEntry::Insert,
                    'a' => InsertEntry::Append,
                    'I' => InsertEntry::FirstNonBlank,
                    'A' => InsertEntry::End,
                    'o' => InsertEntry::OpenBelow,
                    _ => InsertEntry::OpenAbove,
                },
                count,
            },
            _ => return Parse::Invalid,
        };
        Parse::Done(command)
    }
}
