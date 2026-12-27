-- A run with an error has no items: each process is refused with `unknown`, in the
-- units the error says nothing of too, so what is on stdout alone never passes for
-- the words of a legal design (WS-13).
-- RUN: not downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.below(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the run has an error, and only a design without one has items
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of y has no item: the run has an error, and only a design without one has items (in work.below(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of z has no item: the run has an error, and only a design without one has items (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- FILE: t.vhd
entity below is
  port (a : in bit; y : out bit);
end entity;
architecture rtl of below is
begin
  y <= a;
end architecture;
entity top is
  port (a : in bit; y, z : out bit);
end entity;
architecture rtl of top is
begin
  z <= a;
  b : entity work.below port map (a, y);
end architecture;
package unused is
  constant c : integer := missing;
end package;
