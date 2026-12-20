-- An expanded name whose prefix denotes a library and then a package
-- denotes the declaration of the suffix inside that package (LRM 8.3);
-- WORK denotes the current working library (LRM 13.2).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 127..128 e -> work.e@entity
-- CHECK-NEXT: 145..148 bit -> std.standard.bit@type
-- CHECK-NEXT: 164..168 work -> work@library
-- CHECK-NEXT: 169..172 pkg -> work.pkg@package
-- CHECK-NEXT: 173..178 state -> work.pkg.state@type
-- CHECK-NEXT: 188..189 s -> work.e(a).s@signal
-- CHECK-NEXT: 193..197 work -> work@library
-- CHECK-NEXT: 198..201 pkg -> work.pkg@package
-- CHECK-NEXT: 202..203 c -> work.pkg.c@constant
-- CHECK-NEXT: 207..209 st -> work.e(a).st@signal
-- CHECK-NEXT: 213..217 work -> work@library
-- CHECK-NEXT: 218..221 pkg -> work.pkg@package
-- CHECK-NEXT: 222..226 busy -> work.pkg.busy@literal
-- FILE: e.vhd
package pkg is
  constant c : bit := '1';
  type state is (idle, busy);
end package;
entity e is
end entity;
architecture a of e is
  signal s : bit;
  signal st : work.pkg.state;
begin
  s <= work.pkg.c;
  st <= work.pkg.busy;
end architecture;
