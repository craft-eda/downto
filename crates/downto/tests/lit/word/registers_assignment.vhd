-- A conditional assignment with an edge as its last condition is a register, by
-- its equivalent process (WS-7, LRM 11.6, RTL 6.1.3.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 25 : type 8 = type 8'(((a & d) & d))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): '0'
-- CHECK-NEXT: async (s = '1'): '1'
-- CHECK-NEXT: async (l = '1'): a
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register qe : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register qr : type 0, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling c from '1' 'H' to '0' 'L': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: register qv(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': expr 25(0)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 4: register qw : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': expr 25(1 to 2) as type 3
-- CHECK-NEXT: initial: (0, 0) (0 to 1), default
-- CHECK-NEXT: process g in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register qv(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of qe: item 1; resolved
-- CHECK-NEXT: sources of qr: item 2; resolved
-- CHECK-NEXT: sources of qv: item 3, item 5; elements resolved
-- CHECK-NEXT: sources of qw: item 4; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, s, l, en, a, d : in std_logic; q, qe, qr : out std_logic; qv, qw : out std_logic_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  q <= '0' when r = '1' else '1' when s = '1' else a when l = '1' else d when c'event and c = '1';
  qe <= d when rising_edge(c) and en = '1';
  qr <= d after 1 ns when falling_edge(c);
  (qv(0), qw) <= std_logic_vector'(a & d & d) when rising_edge(c);
  g : qv(1) <= d when rising_edge(c) else unaffected;
end architecture;
