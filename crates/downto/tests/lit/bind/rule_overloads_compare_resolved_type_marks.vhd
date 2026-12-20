-- Two subprograms are homographs only if their type marks denote the same
-- types (LRM 4.5.1): the same spelling t names two different types here, so
-- there are two overloads, each completed by its body.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c13(a) architecture e.vhd
-- CHECK-NEXT: 116..119 c13 -> work.c13@entity
-- CHECK-NEXT: 142..143 t -> work.p12.t@type
-- CHECK-NEXT: 187..188 t -> work.c13(a).t@type
-- CHECK-NEXT: 210..211 t -> work.c13(a).t@type
-- CHECK-NEXT: 260..264 work -> work@library
-- CHECK-NEXT: 265..268 p12 -> work.p12@package
-- CHECK-NEXT: 269..270 t -> work.p12.t@type
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p12 is
  type t is range 0 to 3;
end package;
use work.p12.all;
entity c13 is
end entity;
architecture a of c13 is
  procedure f (x : t);
  type t is (aa, bb);
  procedure f (x : t);
  procedure f (x : t) is
  begin
  end procedure;
  procedure f (x : work.p12.t) is
  begin
  end procedure;
begin
end architecture;
