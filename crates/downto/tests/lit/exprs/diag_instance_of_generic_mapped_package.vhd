-- A package with a generic clause and a generic map is generic-mapped, not
-- uninstantiated (LRM 4.7), so no instantiation can name it (LRM 4.9): as a
-- library unit or a declaration, by an alias, and with or without a generic
-- map. The same holds for an interface package (LRM 6.5.5) and for the
-- instance of a package. Nothing selected from such an instance is reported
-- again.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: t.vhd:101..110: error[DT0354]: unit is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:302..304: error[DT0354]: gp is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:352..354: error[DT0354]: al is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:399..401: error[DT0354]: gp is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:575..583: error[DT0354]: instance is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:635..637: error[DT0354]: gp is not an uninstantiated package (LRM 4.7, 6.5.5)
-- CHECK-NEXT: t.vhd:780..781: error[DT0354]: p is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package unit is
  generic (k : integer);
  generic map (k => 1);
end package;
package of_unit is new work.unit generic map (k => 2);
package u is
  package gp is
    generic (k : integer);
    generic map (k => 1);
    constant z : integer := k;
  end package;
  alias al is gp;
  package named is new gp generic map (k => 2);
  package aliased is new al generic map (k => 2);
  package bare is new gp;
  constant c : integer := named.z + bare.z;
  package open_one is
    generic (k : integer := 3);
  end package;
  package instance is new open_one;
  package again is new instance;
  package formal is
    generic (package p is new gp generic map (<>));
  end package;
  package formals is
    generic (package p is new open_one generic map (<>));
    package of_formal is new p;
  end package;
end package;
