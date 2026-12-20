-- An enumeration type declares its literals and, implicitly, equality and
-- ordering (LRM 9.2.3, 9.2.4), MINIMUM and MAXIMUM (5.2.6) and TO_STRING
-- (5.7). Nothing else is predefined for an ordinary enumeration type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.state : enumeration (idle, run, stop)
-- CHECK-NEXT: implicit "=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit maximum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit to_string [work.p.state return std.standard.string]
-- CHECK-NEXT: literal work.p.idle : work.p.state
-- CHECK-NEXT: literal work.p.run : work.p.state
-- CHECK-NEXT: literal work.p.stop : work.p.state
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, run, stop);
end;
