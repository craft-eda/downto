-- The suffix of a use clause may be an operator symbol (LRM 12.4, 8.3).
-- Naming a type mark also imports its enumeration literals (LRM 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 86..90 work -> work@library
-- CHECK-NEXT: 91..92 p -> work.p@package
-- CHECK-NEXT: 93..94 t -> work.p.t@type
-- CHECK-NEXT: 100..104 work -> work@library
-- CHECK-NEXT: 105..106 p -> work.p@package
-- CHECK-NEXT: 107..110 "+" -> work.p."+"@function
-- CHECK-NEXT: 136..137 t -> work.p.t@type
-- CHECK-NEXT: 141..142 a -> work.p.a@literal
-- CHECK-NEXT: 145..146 b -> work.p.b@literal
-- FILE: e.vhd
package p is
  type t is (a, b);
  function "+" (l, r : t) return t;
end package;
use work.p.t;
use work.p."+";
entity e is
  port (x : t := a + b);
end entity;
