-- With an edge by the attribute stable in the guard, GUARD is TRUE for the cycle of
-- the edge alone, and a sole driver of kind register, or of a signal that is not
-- guarded, is a register. A level before an or is the asynchronous branch. The items
-- wait for the signals of the guard and for the data (WS-7, WS-10, LRM 14.7.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 1 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register k : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': v(i)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(1) : type 3, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(2) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 3 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register a : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: falling c from 'U' 'X' '1' 'Z' 'W' 'L' 'H' '-' to '0': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 4 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register q(3) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: rising en from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 1, item 2, item 3, item 6; elements resolved
-- CHECK-NEXT: sources of k: item 0; resolved
-- CHECK-NEXT: sources of a: item 5; resolved
-- CHECK-NEXT: sources of n: item 4; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d : in std_logic; i : in integer range 0 to 3; v : in std_logic_vector(3 downto 0);
        q : out std_logic_vector(0 to 3));
end entity;
architecture rtl of top is
  signal k, a, n : std_logic register;
begin
  g : block (not c'stable and c = '1') is
  begin
    k <= guarded d;
    q(0) <= guarded v(i);
    q(1) <= guarded d after 1 ns;
    q(2) <= d when guard;
    inner : block (guard and en = '1') is
    begin
      n <= guarded d;
    end block;
  end block;
  h : block (r = '1' or (c = '0' and not c'stable)) is
  begin
    a <= guarded '0' when r = '1' else d;
  end block;
  both : block ((not c'stable and c = '1') or (not en'stable and en = '1')) is
  begin
    q(3) <= guarded d;
  end block;
end architecture;
