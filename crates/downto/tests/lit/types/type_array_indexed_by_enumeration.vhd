-- An index subtype may be any discrete type, including an enumeration.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.state : enumeration (a, b, c)
-- CHECK-NEXT: implicit "=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.state, work.p.state return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit maximum [work.p.state, work.p.state return work.p.state]
-- CHECK-NEXT: implicit to_string [work.p.state return std.standard.string]
-- CHECK-NEXT: literal work.p.a : work.p.state
-- CHECK-NEXT: literal work.p.b : work.p.state
-- CHECK-NEXT: literal work.p.c : work.p.state
-- CHECK-NEXT: type work.p.table : array (state : work.p.state) of std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: implicit "=" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.table, work.p.table return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.table, work.p.table return work.p.table]
-- CHECK-NEXT: implicit "&" [work.p.table, std.standard.integer return work.p.table]
-- CHECK-NEXT: implicit "&" [std.standard.integer, work.p.table return work.p.table]
-- CHECK-NEXT: implicit "&" [std.standard.integer, std.standard.integer return work.p.table]
-- CHECK-NEXT: implicit minimum [work.p.table, work.p.table return work.p.table]
-- CHECK-NEXT: implicit maximum [work.p.table, work.p.table return work.p.table]
-- CHECK-NEXT: implicit minimum [work.p.table return std.standard.integer]
-- CHECK-NEXT: implicit maximum [work.p.table return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (a, b, c);
  type table is array (state) of natural;
end;
