-- An item reads its own target like any other signal. An assignment that can
-- keep the value is left to a later version, except where the value read is
-- certainly not the one of its driver alone: with a delay, or for a port of
-- mode `inout` (WS-6, LRM 14.7.3.3).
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
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: y can keep its value on a path of the assignment, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3 downto 2) can keep its value on a path of the assignment, which is not lowered by this version of the stage
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0710]: the driver of d has no item: the paths of the assignment have different delays (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y has no item: y can keep its value on a path of the assignment, which is not lowered by this version of the stage (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of t has no item: t(3 downto 2) can keep its value on a path of the assignment, which is not lowered by this version of the stage (in work.top(rtl))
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
