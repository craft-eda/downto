-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in an entity is used in its architecture.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT:   type work.e.a : incomplete
-- CHECK-NEXT:   type work.e.eb : array (0 to 1 : std.standard.integer) of work.e.a
-- CHECK-NEXT:     implicit "=" [work.e.eb, work.e.eb return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e.eb, work.e.eb return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.e.eb, work.e.eb return work.e.eb]
-- CHECK-NEXT:     implicit "&" [work.e.eb, work.e.a return work.e.eb]
-- CHECK-NEXT:     implicit "&" [work.e.a, work.e.eb return work.e.eb]
-- CHECK-NEXT:     implicit "&" [work.e.a, work.e.a return work.e.eb]
-- CHECK-NEXT:   type work.e.a : array (0 to 1 : std.standard.integer) of work.e.eb
-- CHECK-NEXT:     implicit "=" [work.e.a, work.e.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e.a, work.e.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.e.a, work.e.a return work.e.a]
-- CHECK-NEXT:     implicit "&" [work.e.a, work.e.eb return work.e.a]
-- CHECK-NEXT:     implicit "&" [work.e.eb, work.e.a return work.e.a]
-- CHECK-NEXT:     implicit "&" [work.e.eb, work.e.eb return work.e.a]
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(rtl).s2 : work.e.eb
-- CHECK-NEXT:   type work.e(rtl).r2 : integer range 0 to s2'length
-- CHECK-NEXT:     implicit "=" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.e(rtl).r2, work.e(rtl).r2 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit maximum [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit to_string [work.e(rtl).r2 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "abs" [work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "*" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "/" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "mod" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "rem" [work.e(rtl).r2, work.e(rtl).r2 return work.e(rtl).r2]
-- CHECK-NEXT:     implicit "**" [work.e(rtl).r2, std.standard.integer return work.e(rtl).r2]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  type a;
  type eb is array (0 to 1) of a;
  type a is array (0 to 1) of eb;
end;
architecture rtl of e is
  subtype s2 is eb;
  type r2 is range 0 to s2'length;
begin
end;
