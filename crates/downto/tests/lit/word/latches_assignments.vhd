-- A conditional assignment without a last `else`, with `unaffected` or with the
-- signal itself as the value has a latch. A port of mode `inout` can have the
-- value of another driver, so that one that takes its own value is no latch (WS-8,
-- LRM 6.5.2, 10.5.3, 11.6, 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 6 : type 7 = (c = '1')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch q(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch q(1) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select expr 6: true, (b = '1'): false, else true
-- CHECK-NEXT: data: select expr 6: a, else b
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch q(2 to 3) : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: ((c = '1') and (b = '0'))
-- CHECK-NEXT: data: v as type 8
-- CHECK-NEXT: initial: (2, 2) (2 to 3), given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign q(4) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign io : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): a, else io
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: latch both : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: latch q(5) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: latch q(6) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: latch q(7) : type 3, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: sources of io: item 5; resolved
-- CHECK-NEXT: sources of both: item 6; resolved
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 4, item 7, item 8, item 9; elements resolved
-- CHECK-NEXT: sources of s: item 3; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  generic (n : integer := 0);
  port (a, b, c : in std_logic; v : in std_logic_vector(1 downto 0); io, both : inout std_logic;
        q : out std_logic_vector(0 to 7) := "00001111");
end entity;
architecture rtl of top is
  signal s : std_logic := '1';
begin
  q(0) <= a when c = '1';
  q(1) <= a when c = '1' else unaffected when b = '1' else b;
  q(2 to 3) <= v when c = '1' and b = '0';
  s <= a when c = '1' else s;
  q(4) <= s;
  io <= a when c = '1' else io;
  both <= a when c = '1';
  -- The enable is true or false for all values.
  q(5) <= a when n > 0;
  q(6) <= q(6);
  -- A delay leaves the latch with the delay of the assignment.
  q(7) <= a after 1 ns when c = '1';
end architecture;
