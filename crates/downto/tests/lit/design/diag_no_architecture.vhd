-- A root an error keeps from being elaborated gives a design without units,
-- and the diagnostics say why (DS-2, LRM 7.3.3).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 1
-- CHECK-NEXT: top: not elaborated
-- CHECK-NEXT: t.vhd:{{.*}}: error[DT0430]: entity work.top has no architecture
-- CHECK-NOT: unit
-- FILE: t.vhd
entity top is
end entity;
