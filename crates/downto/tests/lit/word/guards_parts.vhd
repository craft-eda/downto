-- Parts of guarded signals: each part has the kind of its signal, and a composite that
-- is resolved as a whole keeps its value where all its elements have one process as
-- their source. A loop and an aggregate as the target give a driver for each part
-- (WS-10, LRM 6.4.2.3, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 24 : type 8 = (en = '1')
-- CHECK-NEXT: expr 59 : type 8 = (en = '1')
-- CHECK-NEXT: expr 63 : type 12 = type 12'((d & e))
-- CHECK-NEXT: process p1 in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3
-- CHECK-NEXT: item 0: tristate vb(3) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(3) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 1: tristate vb(2) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(2) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 2: tristate vb(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(1) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 3: tristate vb(0) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (v(0) = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process p2 in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: latch vi : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: hold with (i) => d
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process p3 in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: latch split.a : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 24
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 6: latch split.b : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 24
-- CHECK-NEXT: data: e
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: latch alone : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (d, e)
-- CHECK-NEXT: initial: (0, 0), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: tristate twice : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (d, e)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: tristate twice : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (e, d)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: latch vk(3 downto 2) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: v(1 downto 0) as type 11
-- CHECK-NEXT: initial: (0, 0) (3 downto 2), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: latch vk(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: v(3 downto 2) as type 10
-- CHECK-NEXT: initial: (0, 0) (1 downto 0), default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 12, 13
-- CHECK-NEXT: item 12: tristate m : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 59
-- CHECK-NEXT: data: expr 63(0)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: item 13: tristate n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 59
-- CHECK-NEXT: data: expr 63(1)
-- CHECK-NEXT: off: null
-- CHECK-NEXT: sources of alone: item 7; by work.top(rtl).first[work.top(rtl).pairs return work.top(rtl).pair]
-- CHECK-NEXT: 0: nothing, (a => 'U', b => 'U') to 1, (a => 'U', b => 'X') to 2, (a => 'U', b => '0') to 3, (a => 'U', b => '1') to 4, (a => 'U', b => 'Z') to 5, (a => 'U', b => 'W') to 6, (a => 'U', b => 'L') to 7, (a => 'U', b => 'H') to 8, (a => 'U', b => '-') to 9, (a => 'X', b => 'U') to 10, (a => 'X', b => 'X') to 11, (a => 'X', b => '0') to 12, (a => 'X', b => '1') to 13, (a => 'X', b => 'Z') to 14, (a => 'X', b => 'W') to 15, (a => 'X', b => 'L') to 16, (a => 'X', b => 'H') to 17, (a => 'X', b => '-') to 18, (a => '0', b => 'U') to 19, (a => '0', b => 'X') to 20, (a => '0', b => '0') to 21, (a => '0', b => '1') to 22, (a => '0', b => 'Z') to 23, (a => '0', b => 'W') to 24, (a => '0', b => 'L') to 25, (a => '0', b => 'H') to 26, (a => '0', b => '-') to 27, (a => '1', b => 'U') to 28, (a => '1', b => 'X') to 29, (a => '1', b => '0') to 30, (a => '1', b => '1') to 31, (a => '1', b => 'Z') to 32, (a => '1', b => 'W') to 33, (a => '1', b => 'L') to 34, (a => '1', b => 'H') to 35, (a => '1', b => '-') to 36, (a => 'Z', b => 'U') to 37, (a => 'Z', b => 'X') to 38, (a => 'Z', b => '0') to 39, (a => 'Z', b => '1') to 40, (a => 'Z', b => 'Z') to 41, (a => 'Z', b => 'W') to 42, (a => 'Z', b => 'L') to 43, (a => 'Z', b => 'H') to 44, (a => 'Z', b => '-') to 45, (a => 'W', b => 'U') to 46, (a => 'W', b => 'X') to 47, (a => 'W', b => '0') to 48, (a => 'W', b => '1') to 49, (a => 'W', b => 'Z') to 50, (a => 'W', b => 'W') to 51, (a => 'W', b => 'L') to 52, (a => 'W', b => 'H') to 53, (a => 'W', b => '-') to 54, (a => 'L', b => 'U') to 55, (a => 'L', b => 'X') to 56, (a => 'L', b => '0') to 57, (a => 'L', b => '1') to 58, (a => 'L', b => 'Z') to 59, (a => 'L', b => 'W') to 60, (a => 'L', b => 'L') to 61, (a => 'L', b => 'H') to 62, (a => 'L', b => '-') to 63, (a => 'H', b => 'U') to 64, (a => 'H', b => 'X') to 65, (a => 'H', b => '0') to 66, (a => 'H', b => '1') to 67, (a => 'H', b => 'Z') to 68, (a => 'H', b => 'W') to 69, (a => 'H', b => 'L') to 70, (a => 'H', b => 'H') to 71, (a => 'H', b => '-') to 72, (a => '-', b => 'U') to 73, (a => '-', b => 'X') to 74, (a => '-', b => '0') to 75, (a => '-', b => '1') to 76, (a => '-', b => 'Z') to 77, (a => '-', b => 'W') to 78, (a => '-', b => 'L') to 79, (a => '-', b => 'H') to 80, (a => '-', b => '-') to 81
-- CHECK-NEXT: 1: (a => 'U', b => 'U')
-- CHECK-NEXT: 2: (a => 'U', b => 'X')
-- CHECK-NEXT: 3: (a => 'U', b => '0')
-- CHECK-NEXT: 4: (a => 'U', b => '1')
-- CHECK-NEXT: 5: (a => 'U', b => 'Z')
-- CHECK-NEXT: 6: (a => 'U', b => 'W')
-- CHECK-NEXT: 7: (a => 'U', b => 'L')
-- CHECK-NEXT: 8: (a => 'U', b => 'H')
-- CHECK-NEXT: 9: (a => 'U', b => '-')
-- CHECK-NEXT: 10: (a => 'X', b => 'U')
-- CHECK-NEXT: 11: (a => 'X', b => 'X')
-- CHECK-NEXT: 12: (a => 'X', b => '0')
-- CHECK-NEXT: 13: (a => 'X', b => '1')
-- CHECK-NEXT: 14: (a => 'X', b => 'Z')
-- CHECK-NEXT: 15: (a => 'X', b => 'W')
-- CHECK-NEXT: 16: (a => 'X', b => 'L')
-- CHECK-NEXT: 17: (a => 'X', b => 'H')
-- CHECK-NEXT: 18: (a => 'X', b => '-')
-- CHECK-NEXT: 19: (a => '0', b => 'U')
-- CHECK-NEXT: 20: (a => '0', b => 'X')
-- CHECK-NEXT: 21: (a => '0', b => '0')
-- CHECK-NEXT: 22: (a => '0', b => '1')
-- CHECK-NEXT: 23: (a => '0', b => 'Z')
-- CHECK-NEXT: 24: (a => '0', b => 'W')
-- CHECK-NEXT: 25: (a => '0', b => 'L')
-- CHECK-NEXT: 26: (a => '0', b => 'H')
-- CHECK-NEXT: 27: (a => '0', b => '-')
-- CHECK-NEXT: 28: (a => '1', b => 'U')
-- CHECK-NEXT: 29: (a => '1', b => 'X')
-- CHECK-NEXT: 30: (a => '1', b => '0')
-- CHECK-NEXT: 31: (a => '1', b => '1')
-- CHECK-NEXT: 32: (a => '1', b => 'Z')
-- CHECK-NEXT: 33: (a => '1', b => 'W')
-- CHECK-NEXT: 34: (a => '1', b => 'L')
-- CHECK-NEXT: 35: (a => '1', b => 'H')
-- CHECK-NEXT: 36: (a => '1', b => '-')
-- CHECK-NEXT: 37: (a => 'Z', b => 'U')
-- CHECK-NEXT: 38: (a => 'Z', b => 'X')
-- CHECK-NEXT: 39: (a => 'Z', b => '0')
-- CHECK-NEXT: 40: (a => 'Z', b => '1')
-- CHECK-NEXT: 41: (a => 'Z', b => 'Z')
-- CHECK-NEXT: 42: (a => 'Z', b => 'W')
-- CHECK-NEXT: 43: (a => 'Z', b => 'L')
-- CHECK-NEXT: 44: (a => 'Z', b => 'H')
-- CHECK-NEXT: 45: (a => 'Z', b => '-')
-- CHECK-NEXT: 46: (a => 'W', b => 'U')
-- CHECK-NEXT: 47: (a => 'W', b => 'X')
-- CHECK-NEXT: 48: (a => 'W', b => '0')
-- CHECK-NEXT: 49: (a => 'W', b => '1')
-- CHECK-NEXT: 50: (a => 'W', b => 'Z')
-- CHECK-NEXT: 51: (a => 'W', b => 'W')
-- CHECK-NEXT: 52: (a => 'W', b => 'L')
-- CHECK-NEXT: 53: (a => 'W', b => 'H')
-- CHECK-NEXT: 54: (a => 'W', b => '-')
-- CHECK-NEXT: 55: (a => 'L', b => 'U')
-- CHECK-NEXT: 56: (a => 'L', b => 'X')
-- CHECK-NEXT: 57: (a => 'L', b => '0')
-- CHECK-NEXT: 58: (a => 'L', b => '1')
-- CHECK-NEXT: 59: (a => 'L', b => 'Z')
-- CHECK-NEXT: 60: (a => 'L', b => 'W')
-- CHECK-NEXT: 61: (a => 'L', b => 'L')
-- CHECK-NEXT: 62: (a => 'L', b => 'H')
-- CHECK-NEXT: 63: (a => 'L', b => '-')
-- CHECK-NEXT: 64: (a => 'H', b => 'U')
-- CHECK-NEXT: 65: (a => 'H', b => 'X')
-- CHECK-NEXT: 66: (a => 'H', b => '0')
-- CHECK-NEXT: 67: (a => 'H', b => '1')
-- CHECK-NEXT: 68: (a => 'H', b => 'Z')
-- CHECK-NEXT: 69: (a => 'H', b => 'W')
-- CHECK-NEXT: 70: (a => 'H', b => 'L')
-- CHECK-NEXT: 71: (a => 'H', b => 'H')
-- CHECK-NEXT: 72: (a => 'H', b => '-')
-- CHECK-NEXT: 73: (a => '-', b => 'U')
-- CHECK-NEXT: 74: (a => '-', b => 'X')
-- CHECK-NEXT: 75: (a => '-', b => '0')
-- CHECK-NEXT: 76: (a => '-', b => '1')
-- CHECK-NEXT: 77: (a => '-', b => 'Z')
-- CHECK-NEXT: 78: (a => '-', b => 'W')
-- CHECK-NEXT: 79: (a => '-', b => 'L')
-- CHECK-NEXT: 80: (a => '-', b => 'H')
-- CHECK-NEXT: 81: (a => '-', b => '-')
-- CHECK-NEXT: sources of twice: item 8, item 9; refused
-- CHECK-NEXT: sources of split: item 5, item 6; by work.top(rtl).first[work.top(rtl).pairs return work.top(rtl).pair]
-- CHECK-NEXT: 0: nothing, (a => 'U', b => 'U') to 1, (a => 'U', b => 'X') to 2, (a => 'U', b => '0') to 3, (a => 'U', b => '1') to 4, (a => 'U', b => 'Z') to 5, (a => 'U', b => 'W') to 6, (a => 'U', b => 'L') to 7, (a => 'U', b => 'H') to 8, (a => 'U', b => '-') to 9, (a => 'X', b => 'U') to 10, (a => 'X', b => 'X') to 11, (a => 'X', b => '0') to 12, (a => 'X', b => '1') to 13, (a => 'X', b => 'Z') to 14, (a => 'X', b => 'W') to 15, (a => 'X', b => 'L') to 16, (a => 'X', b => 'H') to 17, (a => 'X', b => '-') to 18, (a => '0', b => 'U') to 19, (a => '0', b => 'X') to 20, (a => '0', b => '0') to 21, (a => '0', b => '1') to 22, (a => '0', b => 'Z') to 23, (a => '0', b => 'W') to 24, (a => '0', b => 'L') to 25, (a => '0', b => 'H') to 26, (a => '0', b => '-') to 27, (a => '1', b => 'U') to 28, (a => '1', b => 'X') to 29, (a => '1', b => '0') to 30, (a => '1', b => '1') to 31, (a => '1', b => 'Z') to 32, (a => '1', b => 'W') to 33, (a => '1', b => 'L') to 34, (a => '1', b => 'H') to 35, (a => '1', b => '-') to 36, (a => 'Z', b => 'U') to 37, (a => 'Z', b => 'X') to 38, (a => 'Z', b => '0') to 39, (a => 'Z', b => '1') to 40, (a => 'Z', b => 'Z') to 41, (a => 'Z', b => 'W') to 42, (a => 'Z', b => 'L') to 43, (a => 'Z', b => 'H') to 44, (a => 'Z', b => '-') to 45, (a => 'W', b => 'U') to 46, (a => 'W', b => 'X') to 47, (a => 'W', b => '0') to 48, (a => 'W', b => '1') to 49, (a => 'W', b => 'Z') to 50, (a => 'W', b => 'W') to 51, (a => 'W', b => 'L') to 52, (a => 'W', b => 'H') to 53, (a => 'W', b => '-') to 54, (a => 'L', b => 'U') to 55, (a => 'L', b => 'X') to 56, (a => 'L', b => '0') to 57, (a => 'L', b => '1') to 58, (a => 'L', b => 'Z') to 59, (a => 'L', b => 'W') to 60, (a => 'L', b => 'L') to 61, (a => 'L', b => 'H') to 62, (a => 'L', b => '-') to 63, (a => 'H', b => 'U') to 64, (a => 'H', b => 'X') to 65, (a => 'H', b => '0') to 66, (a => 'H', b => '1') to 67, (a => 'H', b => 'Z') to 68, (a => 'H', b => 'W') to 69, (a => 'H', b => 'L') to 70, (a => 'H', b => 'H') to 71, (a => 'H', b => '-') to 72, (a => '-', b => 'U') to 73, (a => '-', b => 'X') to 74, (a => '-', b => '0') to 75, (a => '-', b => '1') to 76, (a => '-', b => 'Z') to 77, (a => '-', b => 'W') to 78, (a => '-', b => 'L') to 79, (a => '-', b => 'H') to 80, (a => '-', b => '-') to 81
-- CHECK-NEXT: 1: (a => 'U', b => 'U')
-- CHECK-NEXT: 2: (a => 'U', b => 'X')
-- CHECK-NEXT: 3: (a => 'U', b => '0')
-- CHECK-NEXT: 4: (a => 'U', b => '1')
-- CHECK-NEXT: 5: (a => 'U', b => 'Z')
-- CHECK-NEXT: 6: (a => 'U', b => 'W')
-- CHECK-NEXT: 7: (a => 'U', b => 'L')
-- CHECK-NEXT: 8: (a => 'U', b => 'H')
-- CHECK-NEXT: 9: (a => 'U', b => '-')
-- CHECK-NEXT: 10: (a => 'X', b => 'U')
-- CHECK-NEXT: 11: (a => 'X', b => 'X')
-- CHECK-NEXT: 12: (a => 'X', b => '0')
-- CHECK-NEXT: 13: (a => 'X', b => '1')
-- CHECK-NEXT: 14: (a => 'X', b => 'Z')
-- CHECK-NEXT: 15: (a => 'X', b => 'W')
-- CHECK-NEXT: 16: (a => 'X', b => 'L')
-- CHECK-NEXT: 17: (a => 'X', b => 'H')
-- CHECK-NEXT: 18: (a => 'X', b => '-')
-- CHECK-NEXT: 19: (a => '0', b => 'U')
-- CHECK-NEXT: 20: (a => '0', b => 'X')
-- CHECK-NEXT: 21: (a => '0', b => '0')
-- CHECK-NEXT: 22: (a => '0', b => '1')
-- CHECK-NEXT: 23: (a => '0', b => 'Z')
-- CHECK-NEXT: 24: (a => '0', b => 'W')
-- CHECK-NEXT: 25: (a => '0', b => 'L')
-- CHECK-NEXT: 26: (a => '0', b => 'H')
-- CHECK-NEXT: 27: (a => '0', b => '-')
-- CHECK-NEXT: 28: (a => '1', b => 'U')
-- CHECK-NEXT: 29: (a => '1', b => 'X')
-- CHECK-NEXT: 30: (a => '1', b => '0')
-- CHECK-NEXT: 31: (a => '1', b => '1')
-- CHECK-NEXT: 32: (a => '1', b => 'Z')
-- CHECK-NEXT: 33: (a => '1', b => 'W')
-- CHECK-NEXT: 34: (a => '1', b => 'L')
-- CHECK-NEXT: 35: (a => '1', b => 'H')
-- CHECK-NEXT: 36: (a => '1', b => '-')
-- CHECK-NEXT: 37: (a => 'Z', b => 'U')
-- CHECK-NEXT: 38: (a => 'Z', b => 'X')
-- CHECK-NEXT: 39: (a => 'Z', b => '0')
-- CHECK-NEXT: 40: (a => 'Z', b => '1')
-- CHECK-NEXT: 41: (a => 'Z', b => 'Z')
-- CHECK-NEXT: 42: (a => 'Z', b => 'W')
-- CHECK-NEXT: 43: (a => 'Z', b => 'L')
-- CHECK-NEXT: 44: (a => 'Z', b => 'H')
-- CHECK-NEXT: 45: (a => 'Z', b => '-')
-- CHECK-NEXT: 46: (a => 'W', b => 'U')
-- CHECK-NEXT: 47: (a => 'W', b => 'X')
-- CHECK-NEXT: 48: (a => 'W', b => '0')
-- CHECK-NEXT: 49: (a => 'W', b => '1')
-- CHECK-NEXT: 50: (a => 'W', b => 'Z')
-- CHECK-NEXT: 51: (a => 'W', b => 'W')
-- CHECK-NEXT: 52: (a => 'W', b => 'L')
-- CHECK-NEXT: 53: (a => 'W', b => 'H')
-- CHECK-NEXT: 54: (a => 'W', b => '-')
-- CHECK-NEXT: 55: (a => 'L', b => 'U')
-- CHECK-NEXT: 56: (a => 'L', b => 'X')
-- CHECK-NEXT: 57: (a => 'L', b => '0')
-- CHECK-NEXT: 58: (a => 'L', b => '1')
-- CHECK-NEXT: 59: (a => 'L', b => 'Z')
-- CHECK-NEXT: 60: (a => 'L', b => 'W')
-- CHECK-NEXT: 61: (a => 'L', b => 'L')
-- CHECK-NEXT: 62: (a => 'L', b => 'H')
-- CHECK-NEXT: 63: (a => 'L', b => '-')
-- CHECK-NEXT: 64: (a => 'H', b => 'U')
-- CHECK-NEXT: 65: (a => 'H', b => 'X')
-- CHECK-NEXT: 66: (a => 'H', b => '0')
-- CHECK-NEXT: 67: (a => 'H', b => '1')
-- CHECK-NEXT: 68: (a => 'H', b => 'Z')
-- CHECK-NEXT: 69: (a => 'H', b => 'W')
-- CHECK-NEXT: 70: (a => 'H', b => 'L')
-- CHECK-NEXT: 71: (a => 'H', b => 'H')
-- CHECK-NEXT: 72: (a => 'H', b => '-')
-- CHECK-NEXT: 73: (a => '-', b => 'U')
-- CHECK-NEXT: 74: (a => '-', b => 'X')
-- CHECK-NEXT: 75: (a => '-', b => '0')
-- CHECK-NEXT: 76: (a => '-', b => '1')
-- CHECK-NEXT: 77: (a => '-', b => 'Z')
-- CHECK-NEXT: 78: (a => '-', b => 'W')
-- CHECK-NEXT: 79: (a => '-', b => 'L')
-- CHECK-NEXT: 80: (a => '-', b => 'H')
-- CHECK-NEXT: 81: (a => '-', b => '-')
-- CHECK-NEXT: sources of vb: item 0, item 1, item 2, item 3; elements resolved
-- CHECK-NEXT: sources of vk: item 10, item 11; elements resolved
-- CHECK-NEXT: sources of vi: item 4; elements resolved
-- CHECK-NEXT: sources of m: item 12; resolved
-- CHECK-NEXT: sources of n: item 13; resolved
-- CHECK-NEXT: signal twice: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.top(rtl).first[work.top(rtl).pairs return work.top(rtl).pair], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, d, e : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type pair is record a, b : std_logic; end record;
  type pairs is array (natural range <>) of pair;
  function first(x : pairs) return pair is
  begin
    return x(x'left);
  end function;
  signal alone, twice, split : first pair register;
  signal vb : std_logic_vector(3 downto 0) bus;
  signal vk, vi : std_logic_vector(3 downto 0) register;
  signal m, n : std_logic bus;
begin
  g : block (en = '1') is
  begin
    alone <= guarded (d, e);
    twice <= guarded (d, e);
    twice <= guarded (e, d);
    vk(3 downto 2) <= guarded v(1 downto 0);
    vk(1 downto 0) <= guarded v(3 downto 2);
    (m, n) <= guarded std_logic_vector'(d & e);
  end block;
  p1 : process (all) begin
    for j in vb'range loop
      if v(j) = '1' then vb(j) <= d; else vb(j) <= null; end if;
    end loop;
  end process;
  p2 : process (all) begin
    vi <= null;
    if en = '1' then vi(i) <= d; end if;
  end process;
  p3 : process (all) begin
    split.a <= null;
    split.b <= null;
    if en = '1' then split.a <= d; split.b <= e; end if;
  end process;
end architecture;
