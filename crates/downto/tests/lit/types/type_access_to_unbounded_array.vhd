-- An access type may designate an unbounded array (LRM 5.4.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.line_ptr : access std.standard.string
-- CHECK-NEXT: implicit "=" [work.p.line_ptr, work.p.line_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.line_ptr, work.p.line_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.line_ptr]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type line_ptr is access string;
end;
