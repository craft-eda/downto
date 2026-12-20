-- Unlabelled statements declare no label; their regions are still anchored.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label b block
-- CHECK-NEXT: process
-- CHECK-NEXT: block b
-- CHECK-NEXT: process
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process begin wait; end process;
  b : block begin
    process begin wait; end process;
  end block;
end architecture;
