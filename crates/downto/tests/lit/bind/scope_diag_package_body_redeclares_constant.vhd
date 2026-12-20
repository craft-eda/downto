-- The package body extends the package's region (LRM 12.1); redeclaring a
-- non-deferred constant there is a duplicate (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 88..95 integer -> std.standard.integer@type
-- CHECK-NEXT: e.vhd:84..85: error[DT0208]: c is already declared in this declarative region
-- CHECK-NEXT: e.vhd:24..25: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : integer := 1;
end package;
package body p is
  constant c : integer := 2;
end package body;
