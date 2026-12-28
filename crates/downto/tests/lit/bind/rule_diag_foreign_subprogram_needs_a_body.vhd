-- A declaration needs a body (LRM 4.3) where FOREIGN is an attribute of its own and not
-- that of package STANDARD (LRM 16.3), where the specification is of the other class or
-- of another overload (LRM 4.5.3), where it comes before the declaration (LRM 7.2), and
-- where it is not in the declarative part of the declaration (LRM 16.3).
-- rule_foreign_subprogram_needs_no_body.vhd is the twin.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:25..34: error[DT0220]: procedure elsewhere has no body
-- CHECK-NEXT: t.vhd:241..254: error[DT0220]: procedure own_attribute has no body
-- CHECK-NEXT: t.vhd:384..389: error[DT0220]: procedure plain has no body
-- CHECK-NEXT: t.vhd:402..413: error[DT0220]: function other_class has no body
-- CHECK-NEXT: t.vhd:595..603: error[DT0220]: procedure overload has no body
-- CHECK-NEXT: t.vhd:626..634: error[DT0220]: procedure overload has no body
-- CHECK-NEXT: t.vhd:819..823: error[DT0220]: procedure late has no body
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  procedure elsewhere;
end package;
package body p is
  attribute foreign of elsewhere : procedure is "lib elsewhere";
end package body;
entity e is
end entity;
architecture own of e is
  attribute foreign : string;
  procedure own_attribute;
  attribute foreign of own_attribute : procedure is "not foreign";
begin
end architecture;
architecture rtl of e is
  procedure plain;
  function other_class(x : integer) return integer;
  procedure other_class(x : integer);
  attribute foreign of other_class : procedure is "lib procedure";
  procedure overload(x : integer);
  procedure overload(x : bit);
  procedure overload(x, y : bit);
  attribute foreign of overload [integer] : procedure is "lib integer";
  procedure late(x : integer);
  attribute foreign of late : procedure is "lib early";
  procedure late(x : bit);
begin
end architecture;
