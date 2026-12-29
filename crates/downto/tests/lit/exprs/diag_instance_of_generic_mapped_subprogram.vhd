-- A subprogram instantiation names an uninstantiated subprogram (LRM 4.4).
-- One with a generic map is generic-mapped (LRM 4.2.1), an instance is not
-- uninstantiated either, nor is a generic subprogram, an enumeration literal
-- or an object. A signature that selects the generic-mapped one of two
-- subprograms selects no uninstantiated one, and without it the name is of the
-- other. A call of such an instance is not reported again.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: t.vhd:137..138: error[DT0354]: m is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:184..185: error[DT0354]: m is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:567..570: error[DT0354]: two is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:642..648: error[DT0354]: of_two is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:776..778: error[DT0354]: pm is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:903..905: error[DT0354]: ff is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:977..980: error[DT0354]: red is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: t.vhd:1005..1006: error[DT0354]: c is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function m generic (n : integer) generic map (n => 1)
    parameter (x : integer) return integer;
  function named is new m generic map (n => 2);
  function bare is new m;
  constant c : integer := named(1) + bare(1);
  function two generic (n : integer) parameter (x : bit) return integer;
  function two generic (n : integer) generic map (n => 1)
    parameter (x : integer) return integer;
  function of_two is new two [bit return integer] generic map (n => 2);
  function one_of_two is new two generic map (n => 2);
  function mapped_of_two is new two [integer return integer] generic map (n => 2);
  function again is new of_two generic map (n => 2);
  procedure pm generic (n : integer) generic map (n => 1) parameter (x : integer);
  procedure pi is new pm generic map (n => 2);
  package formal is
    generic (function ff (x : bit) return integer);
    function of_formal is new ff;
  end package;
  type colour is (red, blue);
  function of_red is new red;
  function of_c is new c;
end package;
