-- An index constraint may apply to an access type whose designated type is
-- an unbounded array (LRM 5.3.2.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.str_ptr : access std.standard.string
-- CHECK-NEXT: implicit "=" [work.p.str_ptr, work.p.str_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.str_ptr, work.p.str_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.str_ptr]
-- CHECK-NEXT: subtype work.p.str8_ptr : work.p.str_ptr(1 to 8)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type str_ptr is access string;
  subtype str8_ptr is str_ptr(1 to 8);
end;
