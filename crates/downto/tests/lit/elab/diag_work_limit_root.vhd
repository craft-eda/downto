-- Where the root itself takes more work than the limit nothing is elaborated,
-- and DT0471 stands at its name.
-- RUN: not downto elab --max-work 1000 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: not elaborated
-- CHECK-NEXT: t.vhd:7..10: error[DT0471]: nothing of the hierarchy is elaborated: the elaboration takes more than the limit of 1000 units of work
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
begin
  g : for i in 1 to 100000 generate
  end generate;
end architecture;
