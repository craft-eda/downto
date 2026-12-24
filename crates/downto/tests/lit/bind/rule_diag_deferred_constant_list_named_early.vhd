-- A declaration of several constants without a value declares each of them
-- deferred (LRM 6.4.2.1, 6.4.2.2), so none may be named inside the package
-- declaration (LRM 4.8).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:66..67: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NEXT: t.vhd:27..28: note: deferred here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant a, b : integer;
  constant c : integer := b;
end package;
package body p is
  constant a : integer := 1;
  constant b : integer := 2;
end package body;
