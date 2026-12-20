-- Variables may be of an access type (LRM 6.4.2.4).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).int_ptr : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.e(a).int_ptr, work.e(a).int_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).int_ptr, work.e(a).int_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.e(a).int_ptr]
-- CHECK-NEXT: variable work.e(a).process#1.p : work.e(a).int_ptr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type int_ptr is access integer;
begin
  process
    variable p : int_ptr;
  begin
    wait;
  end process;
end;
