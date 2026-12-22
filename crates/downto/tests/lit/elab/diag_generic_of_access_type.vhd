-- A generic constant cannot be of an access type (LRM 6.5.2, DT0311), so
-- the value of its default is never kept: the access value of an allocator
-- designates storage of one evaluation alone (9.3.7). The generic is left
-- unknown, and the declarations that do not read it elaborate as usual.
-- RUN: not downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK: e: work.e(a)
-- CHECK-NEXT:   generic bad_g : ?
-- CHECK-NEXT:   constant ok_k : integer = 1
-- CHECK-NEXT: t.vhd:102..104: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
end package;
use work.p.all;
entity e is
  generic (bad_g : ip := new integer'(3));
end entity;
architecture a of e is
  constant ok_k : integer := 1;
begin
end architecture;
