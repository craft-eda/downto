-- 'Z' is a value like any other where it does not turn a driver off: in a signal that a
-- function of the user resolves, whole or with the array it is a part of, in a type of
-- the user, in a comparison or the operand of a function, in the value that an index
-- which is not static takes from a constant, and as the first value of a signal. An
-- element of a constant with a static index is what it is in the constant (WS-10, LRM
-- 16.8.2.4.10).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s0 : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign s1 : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): d, else "ZZ01" (3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign s2 : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): d, else "ZZ01" (3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign s3 : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): '1', else 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign s4 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = 'Z'): a, else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign s5 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): ieee.std_logic_1164.to_x01z[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a), else ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, 'Z')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign s6 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): table(i), else a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: tristate s7 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (en = '1'): false, else true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign s8 : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of s0: item 0; by work.top(rtl).last[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: 0: nothing, 'U' to 1, 'X' to 2, '0' to 3, '1' to 4, 'Z' to 5, 'W' to 6, 'L' to 7, 'H' to 8, '-' to 9
-- CHECK-NEXT: 1: 'U'
-- CHECK-NEXT: 2: 'X'
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: 5: 'Z'
-- CHECK-NEXT: 6: 'W'
-- CHECK-NEXT: 7: 'L'
-- CHECK-NEXT: 8: 'H'
-- CHECK-NEXT: 9: '-'
-- CHECK-NEXT: sources of s1: item 1; elements by work.top(rtl).last[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: 0: nothing, 'U' to 1, 'X' to 2, '0' to 3, '1' to 4, 'Z' to 5, 'W' to 6, 'L' to 7, 'H' to 8, '-' to 9
-- CHECK-NEXT: 1: 'U'
-- CHECK-NEXT: 2: 'X'
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: 5: 'Z'
-- CHECK-NEXT: 6: 'W'
-- CHECK-NEXT: 7: 'L'
-- CHECK-NEXT: 8: 'H'
-- CHECK-NEXT: 9: '-'
-- CHECK-NEXT: sources of s2: item 2; refused
-- CHECK-NEXT: sources of s3: item 3; unresolved
-- CHECK-NEXT: sources of s4: item 4; resolved
-- CHECK-NEXT: sources of s5: item 5; resolved
-- CHECK-NEXT: sources of s6: item 6; resolved
-- CHECK-NEXT: sources of s7: item 7; resolved
-- CHECK-NEXT: sources of s8: item 8; resolved
-- CHECK-NEXT: signal s2: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.top(rtl).first[work.top(rtl).nibbles return ieee.std_logic_1164.std_ulogic_vector], and to try it for every choice of values takes more than 1048576 steps
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0709]: signal s2 is refused: it is resolved by work.top(rtl).first[work.top(rtl).nibbles return ieee.std_logic_1164.std_ulogic_vector], and to try it for every choice of values takes more than 1048576 steps (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (
    a, en : in std_logic;
    d : in std_logic_vector(3 downto 0);
    i : in integer range 0 to 3
  );
end entity;
architecture rtl of top is
  function last(v : std_ulogic_vector) return std_ulogic is
  begin
    return v(v'right);
  end function;
  type nibbles is array (natural range <>) of std_ulogic_vector(3 downto 0);
  function first(v : nibbles) return std_ulogic_vector is
  begin
    return v(v'left);
  end function;
  type level is ('0', '1', 'Z');
  constant table : std_logic_vector(0 to 3) := "01Z0";
  signal s0 : last std_ulogic;
  signal s1 : (last) std_ulogic_vector(3 downto 0);
  signal s2 : first std_ulogic_vector(3 downto 0);
  signal s3 : level;
  signal s4, s5, s6, s7 : std_logic;
  signal s8 : std_logic := 'Z';
begin
  s0 <= a when en = '1' else 'Z';
  s1 <= d when en = '1' else "ZZ01";
  s2 <= d when en = '1' else "ZZ01";
  s3 <= '1' when en = '1' else 'Z';
  s4 <= a when en = 'Z' else '0';
  s5 <= to_x01z(a) when en = '1' else a and 'Z';
  s6 <= table(i) when en = '1' else a;
  s7 <= table(2) when en = '1' else a;
  s8 <= a;
end architecture;
