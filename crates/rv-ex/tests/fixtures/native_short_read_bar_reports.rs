&[
("ascii", &[65], false, "\"~/inputAtail\" 3L, 16B"),
("ascii", &[65], true, "\"~/inputAtail\" [readonly] 3L, 16B"),
("ff", &[255], false, "\"~/input<ff>tail\" 3L, 16B"),
("ff", &[255], true, "\"~/input<ff>tail\" [readonly] 3L, 16B"),
("five", &[248, 136, 128, 128, 128], false, "\"~/inputtail\" u3L, 16B"),
("five", &[248, 136, 128, 128, 128], true, "\"~/inputtail\" C[readonly] 3L, 16B"),
]
