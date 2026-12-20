-- An entity designator in an attribute specification shall denote a named
-- entity declared in the same declarative part (LRM 7.2); the outer signal
-- s is not declared in the block, and nothing is declared nowhere.
-- RUN: not downto bind --unit work.e attrs.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..14 attrs -> work.attrs@package
-- CHECK-NEXT: 15..18 att -> work.attrs.att@attribute
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 62..63 e -> work.e@entity
-- CHECK-NEXT: 80..83 bit -> std.standard.bit@type
-- CHECK-NEXT: 97..100 att -> work.attrs.att@attribute
-- CHECK-NEXT: 104..111 nothing -> unresolved
-- CHECK-NEXT: 162..165 att -> work.attrs.att@attribute
-- CHECK-NEXT: 169..170 s -> unresolved
-- CHECK-NEXT: e.vhd:104..111: error[DT0206]: nothing is not declared in this declarative part
-- CHECK-NEXT: e.vhd:169..170: error[DT0206]: s is not declared in this declarative part
-- CHECK-NOT: error
-- FILE: attrs.vhd
package attrs is
  attribute att : integer;
end package;
-- FILE: e.vhd
use work.attrs.att;
entity e is
end entity;
architecture a of e is
  signal s : bit;
  attribute att of nothing : signal is 1;
begin
  b : block is
    attribute att of s : signal is 2;
  begin
  end block;
end architecture;
