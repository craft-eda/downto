-- A root that no source declares is a usage error, as for elaboration, and
-- prints no design (DS-2).
-- RUN: not downto design --top work.missing t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: downto-design
-- CHECK: downto: {{.*}}work.missing
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
end architecture;
