-- A part of a process that the design does not know refuses it with `unknown`,
-- and the warning cites the diagnostic that explains it. As it can read the
-- activity of the signals of the unit, their drivers are refused too (WS-2,
-- WS-12, DS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: m
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of y
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of z
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of y: process 1, unknown; unresolved
-- CHECK-NEXT: sources of z: process 2, unknown; unresolved
-- CHECK-NEXT: sources of m: process 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an aggregate of several dimensions, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of m has no item: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an aggregate of several dimensions, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of y has no item: the design has something it does not know, which can read the activity of y (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of z has no item: the design has something it does not know, which can read the activity of z (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (a, b : in bit; y, z : out bit);
end entity;
architecture rtl of top is
  type matrix is array (0 to 1, 0 to 1) of bit;
  signal m : matrix;
begin
  m <= ((a, b), (b, a));
  y <= m(0, 0);
  z <= b;
end architecture;
