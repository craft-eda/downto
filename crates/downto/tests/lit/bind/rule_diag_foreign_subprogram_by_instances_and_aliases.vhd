-- A declaration needs a body (LRM 4.3) where the signature of the specification has
-- another base type (LRM 4.5.3), that of another instance too (LRM 4.9), and where the
-- alias in it denotes another subprogram or one of another class (LRM 6.6.1, 7.2), or the
-- attribute is another (LRM 16.3). rule_foreign_subprogram_by_instances_and_aliases.vhd
-- is the twin.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:305..310: error[DT0220]: procedure fixed has no body
-- CHECK-NEXT: t.vhd:439..445: error[DT0220]: procedure type_u has no body
-- CHECK-NEXT: t.vhd:578..592: error[DT0220]: procedure other_instance has no body
-- CHECK-NEXT: t.vhd:775..783: error[DT0220]: procedure overload has no body
-- CHECK-NEXT: t.vhd:944..952: error[DT0220]: function class_of has no body
-- CHECK-NEXT: t.vhd:1081..1092: error[DT0220]: procedure undecorated has no body
-- CHECK-NOT: error
-- FILE: t.vhd
package holder is
  generic (n : integer);
  type t is (x, y);
  type u is (x, y);
  subtype s is t;
end package;
package i is new work.holder generic map (1);
package j is new work.holder generic map (1);
library ieee;
use ieee.fixed_pkg.all;
entity e is
end entity;
architecture rtl of e is
  procedure fixed(v : in u_ufixed);
  procedure fixed(v : in u_sfixed);
  attribute foreign of fixed [sfixed] : procedure is "lib f";
  procedure type_u(v : in work.i.u);
  procedure type_u(v : in work.i.t);
  attribute foreign of type_u [work.i.s] : procedure is "lib p";
  procedure other_instance(v : in work.j.t);
  procedure other_instance(v : in work.i.t);
  attribute foreign of other_instance [work.i.s] : procedure is "lib q";
  procedure overload(x : in bit);
  procedure overload(x : in integer);
  alias of_overload is overload [bit];
  attribute foreign of of_overload : procedure is "lib r";
  procedure class_of(x : in bit);
  function class_of(x : in bit) return bit;
  alias of_class is class_of [bit];
  attribute foreign of of_class : procedure is "lib s";
  procedure undecorated(x : in bit);
  alias unused is undecorated [bit];
  attribute note : string;
  attribute note of unused : procedure is "not foreign";
begin
end architecture;
