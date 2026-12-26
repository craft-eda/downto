-- A choice of a record aggregate that names no element, or one given before, is an error, which is
-- the reason for the aggregate, as a value and as a target (DS-12, LRM
-- 9.3.3.2, 10.5.2.1).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: pair = work.top(rtl).pair record (x : type 0; y : type 0)
-- CHECK-NEXT: type 2: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 3: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: the value assigned: error, DT0316 at t.vhd:{{[0-9.]+}}: record type pair has no element named z
-- CHECK-NEXT: unknown 1: the value assigned: error, DT0319 at t.vhd:{{[0-9.]+}}: a choice of a record aggregate must be an element name or others
-- CHECK-NEXT: unknown 2: the value assigned: error, DT0319 at t.vhd:{{[0-9.]+}}: element x of record type pair is given more than once
-- CHECK-NEXT: unknown 3: what the assignment does: error, DT0319 at t.vhd:{{[0-9.]+}}: the aggregate of record type pair gives no value for element y
-- CHECK-NEXT: unknown 4: a name of the sensitivity list: error, DT0319 at t.vhd:{{[0-9.]+}}: record type pair has 2 elements, and the aggregate gives more
-- CHECK-NEXT: unknown 5: the value assigned: error, DT0319 at t.vhd:{{[0-9.]+}}: record type pair has 2 elements, and the aggregate gives more
-- CHECK-NEXT: unknown 6: the target: error, DT0316 at t.vhd:{{[0-9.]+}}: record type pair has no element named z
-- CHECK-NEXT: unknown 7: the target: error, DT0319 at t.vhd:{{[0-9.]+}}: a choice of a record aggregate must be an element name or others
-- CHECK-NEXT: unknown 8: a part of the value assigned: error, DT0319 at t.vhd:{{[0-9.]+}}: a choice of a record aggregate must be an element name or others
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: signal p1 : type 1, unresolved at
-- CHECK-NEXT: signal p2 : type 1, unresolved at
-- CHECK-NEXT: signal p3 : type 1, unresolved at
-- CHECK-NEXT: signal p4 : type 1, unresolved at
-- CHECK-NEXT: signal p5 : type 1, unresolved at
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: signal c : type 0, unresolved at
-- CHECK-NEXT: signal d : type 0, unresolved at
-- CHECK-NEXT: signal e : type 0, unresolved at
-- CHECK-NEXT: signal q : type 2, unresolved at
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: p1 <= unknown 0
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: p2 <= unknown 1
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: p3 <= unknown 2
-- CHECK-NEXT: process in block 0: assignment on unknown 3 at
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: process in block 0: assignment on a, unknown 4 at
-- CHECK-NEXT: p5 <= unknown 5
-- CHECK-NEXT: process in block 0: assignment on p1 at
-- CHECK-NEXT: unknown 6 <= p1
-- CHECK-NEXT: process in block 0: assignment on p1 at
-- CHECK-NEXT: unknown 7 <= p1
-- CHECK-NEXT: process in block 0: assignment on p1, a at
-- CHECK-NEXT: q <= (p1 = unknown 8) : type 3
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0316]: record type pair has no element named z
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: a choice of a record aggregate must be an element name or others
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: element x of record type pair is given more than once
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: the aggregate of record type pair gives no value for element y
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: record type pair has 2 elements, and the aggregate gives more
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0316]: record type pair has no element named z
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: a choice of a record aggregate must be an element name or others
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: a choice of a record aggregate must be an element name or others
-- FILE: t.vhd
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  type pair is record
    x, y : bit;
  end record;
  signal p1, p2, p3, p4, p5 : pair;
  signal b, c, d, e : bit;
  signal q : boolean;
begin
  p1 <= (x => a, z => a);
  p2 <= (x => a, 1 => a);
  p3 <= (x => a, x => a);
  p4 <= (x => a);
  p5 <= (a, a, a);
  (x => b, z => c) <= p1;
  (x => d, 1 => e) <= p1;
  q <= p1 = (y => a, b & a => a);
end architecture;
