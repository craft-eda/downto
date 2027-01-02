-- A guarded assignment turns the driver of a guarded signal off while the guard is
-- FALSE. That is a three-state driver with the off value null, and a latch where the
-- signal is of kind register and has no other source. A signal that is not guarded
-- keeps its value in a latch. GUARD is replaced by its condition, also in the guard
-- of a block inside and in a process (WS-10, LRM 11.2, 11.6, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 1 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: tristate b : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: tristate pb : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: select (r = '1'): d, else e
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch one : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: select (r = '1'): d, else e
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: tristate two : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: latch w : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: latch q(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign q(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): d, else e
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign q(2) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case (en = '1'), true: d, false: e
-- CHECK-NEXT: process p in block 1 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: latch q(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: tristate two : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: ((en = '1') or (r = '1'))
-- CHECK-NEXT: data: e
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: latch q(4) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: ((en = '1') or (r = '1'))
-- CHECK-NEXT: data: e
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 3 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: tristate b : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: 'U'
-- CHECK-NEXT: off: null
-- CHECK-NEXT: process in block 3 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: latch q(5) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of pb: item 1; resolved
-- CHECK-NEXT: sources of q: item 5, item 6, item 7, item 8, item 10, item 12; elements resolved
-- CHECK-NEXT: sources of b: item 0, item 11; resolved
-- CHECK-NEXT: sources of one: item 2; resolved
-- CHECK-NEXT: sources of two: item 3, item 9; resolved
-- CHECK-NEXT: sources of w: item 4; by work.top(rtl).wired[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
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
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, r, d, e : in std_logic; pb : out std_logic bus; q : out std_logic_vector(0 to 5));
end entity;
architecture rtl of top is
  function wired(x : std_ulogic_vector) return std_ulogic is
  begin
    return x(x'left);
  end function;
  signal b : std_logic bus;
  signal one, two : std_logic register := '1';
  signal w : wired std_ulogic register;
begin
  g : block (en = '1') is
  begin
    b <= guarded d;
    pb <= guarded d when r = '1' else e;
    one <= guarded d when r = '1' else e;
    two <= guarded d;
    w <= guarded d;
    q(0) <= guarded d;
    q(1) <= d when guard else e;
    with guard select q(2) <= d when true, e when false;
    p : process (guard, d) begin
      if guard then
        q(3) <= d;
      end if;
    end process;
    inner : block (guard or r = '1') is
    begin
      two <= guarded e;
      q(4) <= guarded e;
    end block;
  end block;
  never : block (false) is
  begin
    b <= guarded e;
    q(5) <= guarded e;
  end block;
end architecture;
