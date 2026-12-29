-- A signal that is assigned its own value keeps it only if no other source can
-- decide about it: another process, a port of an instance or of a block, or a
-- resolution function of the user. The parts of a signal count apart. Where there
-- can be one, or a delay, the item reads the signal (WS-6, LRM 14.7.3.2,
-- 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of y: item 0; resolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: latch s(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: latch s(2 downto 1) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: (a, en)
-- CHECK-NEXT: initial: (0, 0) (2 downto 1), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch s(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch r.f : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign r.g : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: en
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign s(5 downto 4) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): (a, en), else s(5 downto 4)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: latch s(6) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign s(7) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else s(7)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign t(2 downto 1) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): (a, en), else t(2 downto 1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign t(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: latch t(3) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: assign u : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else u
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: assign w : type 0, start run, reject 1000000 fs inertial after 1000000 fs, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else w
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: assign io(0) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else io(0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14
-- CHECK-NEXT: item 14: assign io(1) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else io(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: assign b : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else b
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 16
-- CHECK-NEXT: item 16: latch y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of io: item 13, item 14; elements resolved
-- CHECK-NEXT: sources of s: item 0, item 1, item 2, item 5, item 6, item 7, instance 0 connection 1, instance 0 connection 2; elements resolved
-- CHECK-NEXT: sources of t: item 8, item 9, item 10; elements resolved
-- CHECK-NEXT: sources of r: item 3, item 4; fields (resolved, resolved)
-- CHECK-NEXT: sources of u: item 11; by work.top(rtl).any[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: 0: nothing, 'U' to 1, 'X' to 2, '0' to 3, '1' to 4, 'Z' to 5, 'W' to 6, 'L' to 7, 'H' to 8, '-' to 9
-- CHECK-NEXT: 1: 'X'
-- CHECK-NEXT: 2: 'X'
-- CHECK-NEXT: 3: 'X'
-- CHECK-NEXT: 4: 'X'
-- CHECK-NEXT: 5: 'X'
-- CHECK-NEXT: 6: 'X'
-- CHECK-NEXT: 7: 'X'
-- CHECK-NEXT: 8: 'X'
-- CHECK-NEXT: 9: 'X'
-- CHECK-NEXT: sources of b: item 15, block 1 connection 0; resolved
-- CHECK-NEXT: sources of w: item 12; resolved
-- CHECK-NEXT: sources of y: item 16; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (a : in std_logic; y : out std_logic; z : inout std_logic);
end entity;
architecture rtl of leaf is
begin
  y <= a;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, en : in std_logic; q : out std_logic; io : inout std_logic_vector(0 to 1));
end entity;
architecture rtl of top is
  function any (list : std_ulogic_vector) return std_ulogic is
  begin
    return 'X';
  end function;
  type pair is record
    f, g : std_logic;
  end record;
  signal s : std_logic_vector(7 downto 0);
  signal t : std_logic_vector(3 downto 0);
  signal r : pair;
  signal u : any std_ulogic;
  signal b, w : std_logic;
begin
  -- Each has elements of its own.
  s(0) <= a when en = '1' else s(0);
  s(2 downto 1) <= (a, en) when en = '1' else s(2 downto 1);
  s(3) <= a when en = '1' else s(3);
  r.f <= a when en = '1' else r.f;
  r.g <= en;
  -- The port `y` is another source of the element 5, and `z` can be one of 7.
  s(5 downto 4) <= (a, en) when en = '1' else s(5 downto 4);
  s(6) <= a when en = '1' else s(6);
  s(7) <= a when en = '1' else s(7);
  i : entity work.leaf port map (a, s(5), s(7));
  -- Another process assigns to an element of the slice.
  t(2 downto 1) <= (a, en) when en = '1' else t(2 downto 1);
  t(1) <= a;
  t(3) <= a when en = '1' else t(3);
  u <= a when en = '1' else u;
  -- The value of the signal is not yet that of the driver.
  process (all) begin
    if en = '1' then w <= a after 1 ns; else w <= w after 1 ns; end if;
  end process;
  -- What is outside can decide about a port of mode `inout`.
  process (all) begin
    if en = '1' then io(0) <= a; else io(0) <= io(0); end if;
  end process;
  process (all) begin
    io(1) <= io(1);
    if en = '1' then io(1) <= a; end if;
  end process;
  k : block
    port (y : out std_logic);
    port map (y => b);
  begin
    y <= a when en = '1' else y;
  end block;
  b <= a when en = '1' else b;
end architecture;
