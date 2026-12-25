-- A constant declaration that does not parse is reported as that alone: its
-- value may be what the parser could not place, so neither the rule for a
-- constant without a value (LRM 6.4.2.2) nor that for a deferred constant
-- without a full declaration (LRM 4.8) is applied to it. The declaration
-- after it parses, and is checked.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:36..36: error[DT0101]: expected ';'
-- CHECK-NEXT: t.vhd:53..55: error[DT0220]: deferred constant p2 has no full declaration
-- CHECK-NEXT: t.vhd:185..185: error[DT0101]: expected ';'
-- CHECK-NEXT: t.vhd:202..203: error[DT0223]: constant r has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK-NEXT: t.vhd:248..248: error[DT0101]: expected an expression
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant p1 : integer = 3;
  constant p2 : integer;
end package;
package body p is
end package body;
entity e is
end entity;
architecture a of e is
  constant q : integer = 3;
  constant r : integer;
  constant s : integer range 0 to;
begin
end architecture;
