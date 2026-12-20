-- A library logical name is visible only through a library clause (LRM 13.2);
-- without one, foo is undeclared and the rest of the expanded name is not
-- reported again.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 foo -> unresolved
-- CHECK-NEXT: 64..67 pkg -> unresolved
-- CHECK-NEXT: 68..69 t -> unresolved
-- CHECK-NEXT: e.vhd:60..63: error[DT0206]: foo is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal u : foo.pkg.t;
begin
end architecture;
