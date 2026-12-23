-- Under --strict the range of a for generate statement and the condition
-- of an if generate statement that read an external constant name are
-- DT0912 (LRM 9.4.3, 11.8); the hierarchy is the same as by default, each
-- generate statement elaborated with the value of the object.
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.g : integer -> :top:u:g
-- CHECK-NEXT:   external constant .top.u.g : integer -> :top:u:g
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:   gf(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:   gf(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:   gf(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:   gf(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:   gi: if generate, alternative 1
-- CHECK-NEXT: t.vhd:204..242: error[DT0912]: the discrete range of a for generate statement depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:286..323: error[DT0912]: the condition of an if generate statement depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is generic (g : integer := 3); end entity;
architecture a of leaf is begin end architecture;
entity top is end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  gf : for i in 0 to << constant .top.u.g : integer >> generate
  begin
  end generate;
  gi : if << constant .top.u.g : integer >> = 3 generate
  begin
  end generate;
end architecture;
