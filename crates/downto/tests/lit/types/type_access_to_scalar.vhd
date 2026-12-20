-- An access type gets equality and DEALLOCATE (LRM 5.4.3); the designated
-- subtype is shown after `access`.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.int_ptr : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.int_ptr, work.p.int_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.int_ptr, work.p.int_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.int_ptr]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type int_ptr is access integer;
end;
