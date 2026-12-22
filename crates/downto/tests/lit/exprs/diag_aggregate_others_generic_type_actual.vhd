-- A generic constant whose formal is of a generic type, or of a type of a
-- generic package, has in the instance the subtype that the actuals of
-- those generics give it. Where that subtype is not fully constrained, an
-- aggregate with others as the actual, enclosed in parentheses or not, has
-- no index range (DT0319; LRM 6.5.7.2, 9.3.3.3 a).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: work.gu entity t.vhd
-- CHECK-NEXT: work.gu(a) architecture t.vhd
-- CHECK-NEXT:   335..350 (others => '1') : error
-- CHECK-NEXT:   346..349 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   412..429 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   413..428 (others => 'a') : error
-- CHECK-NEXT:   424..427 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   537..552 (others => '1') : error
-- CHECK-NEXT:   548..551 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT: work.r package t.vhd
-- CHECK-NEXT: t.vhd:335..350: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:413..428: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:537..552: error[DT0319]: the index range of an aggregate with others is not determined here: vec has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t; constant c : t);
end;
package q is
  generic (type e);
  type vec is array (natural range <>) of e;
end;
package r is
  generic (package p is new work.q generic map (<>); constant c : p.vec);
end;
entity gu is end;
architecture a of gu is
  package ip is new work.gp generic map (t => bit_vector, c => (others => '1'));
  package iq is new work.gp generic map (t => string, c => ((others => 'a')));
  package qi is new work.q generic map (e => bit);
  package ri is new work.r generic map (p => qi, c => (others => '1'));
begin
end;
