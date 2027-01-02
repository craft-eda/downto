-- A process that drives a signal whose activity the design observes has no
-- item: the item does not make the signal active in the same cycles. The
-- activity is that of the whole net, through ports, aliases, signal parameters
-- and guard conditions with an edge (WS-2, LRM 14.7.3.1, 14.7.4, 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of o
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of o: process 0; resolved
-- CHECK: unit 1: work.watch(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute active reads the time, the activity or a driver
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of o: process 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of c
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of d
-- CHECK-NEXT: without item: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of f
-- CHECK-NEXT: without item: f
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the process waits for the attribute quiet
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of g
-- CHECK-NEXT: without item: g
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (wait) at t.vhd:{{[0-9.]+}}: the process waits in a procedure
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign h : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign l : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 2 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of k
-- CHECK-NEXT: without item: k
-- CHECK-NEXT: sources of c: process 0; resolved
-- CHECK-NEXT: sources of d: process 1; resolved
-- CHECK-NEXT: sources of e: instance 0 connection 1; resolved
-- CHECK-NEXT: sources of f: process 3; resolved
-- CHECK-NEXT: sources of g: process 5; resolved
-- CHECK-NEXT: sources of h: item 0; resolved
-- CHECK-NEXT: sources of k: process 9; resolved
-- CHECK-NEXT: sources of l: item 1; resolved
-- CHECK-NEXT: sources of o: instance 1 connection 1; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design reads the activity of o (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of o has no item: the attribute active reads the time, the activity or a driver (in work.watch(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0707]: the process has no items: the process waits in a procedure (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of c has no item: the design reads the activity of c (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of d has no item: the design reads the activity of d (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of f has no item: the design reads the activity of f (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the process has no items: the process waits for the attribute quiet (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of g has no item: the design reads the activity of g (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of k has no item: the design reads the activity of k (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (i : in std_logic; o : out std_logic; t : in bit);
end entity;
architecture rtl of leaf is
begin
  o <= i;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity watch is
  port (i : in std_logic; o : out boolean);
end entity;
architecture rtl of watch is
begin
  o <= i'active;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic);
end entity;
architecture rtl of top is
  signal c, d, e, f, g, h, k, l, m : std_logic;
  signal o : boolean;
  alias n : std_logic is f;
  procedure p(signal x : in std_logic) is
  begin
    wait until x'active;
  end procedure;
begin
  c <= a and b;
  d <= a or b;
  process (d'transaction) begin end process;
  u : entity work.leaf port map (i => a, o => e, t => c'transaction);
  w : entity work.watch port map (i => e, o => o);
  f <= a;
  process begin wait until n'quiet(1 ns); end process;
  g <= a;
  p(g);
  h <= a;
  q : block (h = '1' and not h'stable) begin end block;
  r : block (rising_edge(k)) begin k <= a; end block;
  l <= a;
  s : block (l = '1') begin end block;
end architecture;
