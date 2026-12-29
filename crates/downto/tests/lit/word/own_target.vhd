-- An item reads its own target like any other signal. An assignment that gives a
-- signal the value it has keeps the value of the driver, which makes a latch,
-- except where that value is certainly not the one of its driver alone: with a
-- delay, or for a port of mode `inout`. One that keeps a part inside of another
-- value is not lowered (WS-6, WS-8, LRM 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](x, a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign s : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (s(2 downto 0) & a) as type 3
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign io : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (en = '1'): a, else io
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (delay) at t.vhd:{{[0-9.]+}}: the paths of the assignment have different delays
-- CHECK-NEXT: without item: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3 downto 2) can keep a part of its value on a path of the process, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: sources of io: item 2; resolved
-- CHECK-NEXT: sources of x: item 0; resolved
-- CHECK-NEXT: sources of y: item 3; resolved
-- CHECK-NEXT: sources of s: item 1; elements resolved
-- CHECK-NEXT: sources of t: process 5; elements resolved
-- CHECK-NEXT: sources of d: process 3; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of d has no item: the paths of the assignment have different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: t(3 downto 2) can keep a part of its value on a path of the process, which is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, en : in std_logic; v : in std_logic_vector(3 downto 0); io : inout std_logic;
        x, y : buffer std_logic; s, t : buffer std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  signal d : std_logic;
begin
  x <= x and a;
  s <= s(2 downto 0) & a;
  io <= a when en = '1' else io;
  d <= a when en = '1' else d after 1 ns;
  y <= a when en = '1' else y;
  t <= v when en = '1' else t(3 downto 2) & v(1 downto 0);
end architecture;
