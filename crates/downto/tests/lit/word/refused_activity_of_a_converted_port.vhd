-- The activity of the actual of a port that is converted is that of the port:
-- the driver of the port is refused where the actual is read by its activity.
-- So is that of a port whose function reads the activity of a signal, as it can
-- have another value whenever the port is active (WS-2, LRM 6.5.7.1, 14.7.3.2,
-- 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.source(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of o
-- CHECK-NEXT: without item: o
-- CHECK: unit 1: work.plain(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of o
-- CHECK-NEXT: without item: o
-- CHECK: unit 2: work.top(rtl)
-- CHECK: instance x in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: subprogram 0(port 1) => p
-- CHECK-NEXT: instance y in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: subprogram 1(port 1) => q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of r
-- CHECK-NEXT: without item: r
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design reads the activity of o (in work.source(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design reads the activity of o (in work.plain(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of r has no item: the design reads the activity of r (in work.top(rtl))
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function inv (b : bit) return bit;
end package;
package body p is
  function inv (b : bit) return bit is begin return not b; end function;
end package body;
entity source is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of source is
begin
  o <= i;
end architecture;
entity plain is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of plain is
begin
  o <= i;
end architecture;
use work.p.all;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal p, q, r : bit;
  impure function watch (b : bit) return bit is
  begin
    if r'active then return '1'; end if;
    return b;
  end function;
begin
  r <= a;
  x : entity work.source port map (i => a, inv(o) => p);
  y : entity work.plain port map (i => a, watch(o) => q);
  process (p'transaction) begin end process;
end architecture;
