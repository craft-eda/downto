-- A type declaration implicitly declares its predefined operations in its
-- own declarative part (LRM 5.2.6, 9.2.3). So an attribute specification
-- through an alias of one stands in that part (LRM 6.6.1, 7.2): not in an
-- architecture for the operation of a type of a package.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:267..270: error[DT0331]: attribute att of a predefined operation, which alias eq denotes, must be specified in the declarative part that declares it
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  type t is (a, b);
end package;
entity e is
end entity;
architecture x of e is
  type own is (c, d);
  attribute att : integer;
  alias eq is work.pk."=" [work.pk.t, work.pk.t return boolean];
  alias mine is "=" [own, own return boolean];
  attribute att of eq : function is 1;
  attribute att of mine : function is 1;
begin
end architecture;
