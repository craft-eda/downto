-- As in `refused_foreign_subprogram`, for an impure function that is called while a
-- process is elaborated, a call the design does not show (WS-2, LRM 4.2.1, 14.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: work.p.probe, which has the attribute FOREIGN, can read the activity of s (LRM 20.4.2, 21.3.2.5)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: work.p.probe, which has the attribute FOREIGN, can read the activity of t (LRM 20.4.2, 21.3.2.5)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the subtype of variable v
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK-NEXT: sources of t: process 1, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: work.p.probe, which has the attribute FOREIGN, can read the activity of s (LRM 20.4.2, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of t has no item: work.p.probe, which has the attribute FOREIGN, can read the activity of t (LRM 20.4.2, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable v is not evaluated (call) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: the design does not know the subtype of variable v (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the subtype of variable v is not evaluated (call) (in work.top(rtl))
-- FILE: t.vhd
package p is
  impure function probe return integer;
  attribute foreign of probe : function is "lib probe";
end package;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
begin
  s <= a;
  t <= a;
  process (a)
    variable v : bit_vector(0 to work.p.probe);
  begin
    v(0) := a;
  end process;
end architecture;
