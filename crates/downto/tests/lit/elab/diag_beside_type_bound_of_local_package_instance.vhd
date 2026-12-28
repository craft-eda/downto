-- The errors of an architecture are reported beside a type whose bound reads a
-- constant of a package instance declared there, whatever form the generic map
-- of the instance has: a default expression has the type of its constant (LRM
-- 6.4.2.2) and its value belongs to the subtype (LRM 6.4.2.1).
-- RUN: not downto elab --top work.direct t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:386..390: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NEXT: t.vhd:431..432: error[DT0400]: value 5 is outside the range 0 to 1 of integer
-- CHECK-NEXT: t.vhd:628..632: error[DT0302]: expression of type boolean where type integer is required
-- CHECK-NEXT: t.vhd:835..839: error[DT0302]: expression of type boolean where type integer is required
-- FILE: t.vhd
package g is
  generic (n : integer := 7; function "+"(l, r : integer) return integer is <>);
  constant c : integer := 2 * n;
  constant d : integer := n + 1;
end package;
package al is
  alias a is work.g;
end package;
entity direct is end entity;
architecture rtl of direct is
  package i is new work.g generic map (n => 2 + 1);
  type t is range 0 to i.c;
  constant z : integer := true;
  constant y : integer range 0 to 1 := 5;
begin
end architecture;
entity aliased is end entity;
architecture rtl of aliased is
  package i is new work.al.a generic map (n => 2 + 1);
  type t is range 0 to i.c;
  constant z : integer := true;
begin
end architecture;
entity symbol is end entity;
architecture rtl of symbol is
  package i is new work.g generic map (n => 2 + 1, "+" => "*");
  type t is range 0 to i.c;
  constant z : integer := true;
begin
end architecture;
