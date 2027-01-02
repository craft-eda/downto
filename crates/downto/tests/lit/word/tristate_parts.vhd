-- The elements of a signal have drivers of their own. A driver that is 'Z' in some
-- elements is divided where they change: each run of elements that is 'Z' on the same
-- paths is one item, and one element is not an array. It is a three-state driver, an assignment of 'Z', or one of a
-- value without it. The values are taken apart for that, through concatenations,
-- aggregates, conversions, records, arrays of arrays and parts of constants (WS-10,
-- LRM 10.5.2.2, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 5 : type 14 = (en = '1')
-- CHECK-NEXT: expr 58 : type 14 = (oe = '1')
-- CHECK-NEXT: expr 62 : type 14 = select (en = '1'): false, else true
-- CHECK-NEXT: expr 67 : type 14 = (en = '1')
-- CHECK-NEXT: expr 69 : type 5 = d(3 downto 0)
-- CHECK-NEXT: expr 70 : type 22 = d(6 downto 0)
-- CHECK-NEXT: expr 95 : type 14 = (en = '1')
-- CHECK-NEXT: expr 111 : type 14 = (en = '1')
-- CHECK-NEXT: expr 113 : type 15 = d(7 downto 4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign s0(7 downto 6) : type 31, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "ZZ" (7 downto 6)
-- CHECK-NEXT: item 1: assign s0(5 downto 0) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(5 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: tristate s1(7 downto 4) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 5: false, else true
-- CHECK-NEXT: data: d(7 downto 4)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 3: assign s1(3 downto 0) : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 5: half(3 downto 0), else d(3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5
-- CHECK-NEXT: item 4: tristate s2(7 downto 4) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (en = '1'): false, else true
-- CHECK-NEXT: data: d(7 downto 4)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 5: assign s2(3 downto 0) : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7, 8, 9, 10, 11
-- CHECK-NEXT: item 6: assign s3(7) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: item 7: assign s3(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 'Z'
-- CHECK-NEXT: item 8: assign s3(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(3 downto 3)(3)
-- CHECK-NEXT: item 9: assign s3(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 'Z'
-- CHECK-NEXT: item 10: assign s3(3 downto 2) : type 32, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(1 downto 0) as type 32
-- CHECK-NEXT: item 11: assign s3(1 downto 0) : type 17, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "ZZ" (1 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12, 13, 14
-- CHECK-NEXT: item 12: assign s3(7 downto 4) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (7 => a, 6 downto 4 => en)
-- CHECK-NEXT: item 13: assign s3(3 downto 1) : type 33, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "ZZZ" (3 downto 1)
-- CHECK-NEXT: item 14: assign s3(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: en
-- CHECK-NEXT: process p4 in block 0 at t.vhd:{{[0-9.]+}}: items 15, 16
-- CHECK-NEXT: item 15: tristate s4(7 downto 4) : type 15, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d(3 downto 0) as type 15
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 16: tristate s4(3 downto 0) : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (oe = '1')
-- CHECK-NEXT: data: d(7 downto 4) as type 5
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process p5 in block 0 at t.vhd:{{[0-9.]+}}: items 17, 18, 19, 20, 21
-- CHECK-NEXT: item 17: assign s5(7 downto 7) : type 34, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(7 downto 7)
-- CHECK-NEXT: item 18: tristate s5(6 downto 4) : type 35, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 62
-- CHECK-NEXT: data: d(6 downto 4)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 19: tristate s5(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 58: true, else expr 62
-- CHECK-NEXT: data: select expr 58: a, else d(3)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 20: tristate s5(2 downto 1) : type 36, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 62
-- CHECK-NEXT: data: d(2 downto 1)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 21: assign s5(0 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(0 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 22, 23, 24
-- CHECK-NEXT: item 22: tristate up(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 67
-- CHECK-NEXT: data: expr 69(3)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 23: assign up(1 to 3) : type 37, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 67: expr 69(2 downto 0) as type 37, else expr 70(6 downto 4) as type 37
-- CHECK-NEXT: item 24: tristate up(4 to 7) : type 39, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 67: false, else true
-- CHECK-NEXT: data: expr 70(3 downto 0) as type 39
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 25, 26
-- CHECK-NEXT: item 25: assign u(7) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 'Z'
-- CHECK-NEXT: item 26: tristate u(6 downto 0) : type 40, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (en = '1'): false, else true
-- CHECK-NEXT: data: d(6 downto 0) as type 40
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 27, 28
-- CHECK-NEXT: item 27: tristate r0.x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 95
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 28: tristate r0.w : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 95: false, else true
-- CHECK-NEXT: data: d(3 downto 0)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 29
-- CHECK-NEXT: item 29: tristate r1 : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (a, d(3 downto 0))
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 30, 31, 32, 33, 34
-- CHECK-NEXT: item 30: tristate l(0) : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 111: false, else true
-- CHECK-NEXT: data: d(3 downto 0)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 31: tristate l(1)(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 111
-- CHECK-NEXT: data: expr 113(7)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 32: assign l(1)(2 downto 1) : type 36, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 111: expr 113(6 downto 5) as type 36, else "01" (2 downto 1)
-- CHECK-NEXT: item 33: tristate l(1)(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 111
-- CHECK-NEXT: data: expr 113(4)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 34: tristate l(2) : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: expr 111
-- CHECK-NEXT: data: expr 113 as type 5
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 35
-- CHECK-NEXT: item 35: tristate o0(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (0 => a)(0)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 36
-- CHECK-NEXT: item 36: tristate o1(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d(1 downto 1) as type 10(0)
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 37, 38
-- CHECK-NEXT: item 37: tristate o2(3 downto 1) : type 33, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](d(7 downto 5)) as type 33
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: item 38: assign o2(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 'Z'
-- CHECK-NEXT: sources of s0: item 0, item 1; elements resolved
-- CHECK-NEXT: sources of s1: item 2, item 3; elements resolved
-- CHECK-NEXT: sources of s2: item 4, item 5; elements resolved
-- CHECK-NEXT: sources of s3: item 6, item 7, item 8, item 9, item 10, item 11, item 12, item 13, item 14; elements resolved
-- CHECK-NEXT: sources of s4: item 15, item 16; elements resolved
-- CHECK-NEXT: sources of s5: item 17, item 18, item 19, item 20, item 21; elements resolved
-- CHECK-NEXT: sources of up: item 22, item 23, item 24; elements resolved
-- CHECK-NEXT: sources of u: item 25, item 26; elements resolved
-- CHECK-NEXT: sources of r0: item 27, item 28; fields (resolved, elements resolved)
-- CHECK-NEXT: sources of r1: item 29; fields (resolved, elements resolved)
-- CHECK-NEXT: sources of l: item 30, item 31, item 32, item 33, item 34; elements elements resolved
-- CHECK-NEXT: sources of o2: item 37, item 38; elements resolved
-- CHECK-NEXT: sources of o0: item 35; elements resolved
-- CHECK-NEXT: sources of o1: item 36; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  port (
    a, en, oe : in std_logic;
    d : in std_logic_vector(7 downto 0);
    n : in unsigned(7 downto 0)
  );
end entity;
architecture rtl of top is
  type pair is record
    x : std_logic;
    w : std_logic_vector(3 downto 0);
  end record;
  type list is array (0 to 2) of std_logic_vector(3 downto 0);
  constant half : std_logic_vector(7 downto 0) := "ZZZZ0001";
  constant none : std_logic_vector(7 downto 0) := (others => 'Z');
  constant all_off : pair := (x => 'Z', w => "ZZZZ");
  signal s0, s1, s2, s3, s4, s5 : std_logic_vector(7 downto 0);
  signal up : std_logic_vector(0 to 7);
  signal u : unsigned(7 downto 0);
  signal r0, r1 : pair;
  signal l : list;
  signal o2 : std_logic_vector(3 downto 0);
  signal o0, o1 : std_logic_vector(0 downto 0);
begin
  s0 <= "ZZ" & d(5 downto 0);
  s1 <= half when en = '1' else d;
  s2 <= none(7 downto 4) & d(3 downto 0) when en = '1' else d;
  s3 <= std_logic_vector'("1") & 'Z' & d(3 downto 3) & 'Z' & d(1 downto 0) & none(1 downto 0);
  s3 <= (7 => a, 3 downto 1 => 'Z', others => en);
  p4 : process (all) begin
    s4 <= none;
    if en = '1' then s4(7 downto 4) <= d(3 downto 0); end if;
    if oe = '1' then s4(3 downto 0) <= d(7 downto 4); end if;
  end process;
  p5 : process (all) begin
    s5 <= d;
    if en = '1' then s5(6 downto 1) <= "ZZZZZZ"; end if;
    if oe = '1' then s5(3) <= a; end if;
  end process;
  up <= d(3 downto 0) & none(3 downto 0) when en = '1' else none(0) & d(6 downto 0);
  u <= unsigned(none) when en = '1' else unsigned(std_logic_vector'("Z" & d(6 downto 0)));
  r0 <= (x => a, w => "ZZZZ") when en = '1' else (x => 'Z', w => d(3 downto 0));
  r1 <= (a, d(3 downto 0)) when en = '1' else all_off;
  l <= (0 => "ZZZZ", others => d(7 downto 4)) when en = '1' else (d(3 downto 0), "Z01Z", "ZZZZ");
  o0 <= (0 => a) when en = '1' else "Z";
  o1 <= d(1 downto 1) when en = '1' else none(0 downto 0);
  o2 <= (not d(7 downto 5)) & 'Z' when en = '1' else (others => 'Z');
end architecture;
