-- Unlabelled statements declare no label. An unlabelled process has no region in
-- the item tree, so adding or removing one is a body edit; its body is still lowered.
-- RUN: downto hir --bodies e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label b block
-- CHECK-NEXT: block b
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: b: block
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: wait
-- CHECK-NEXT: body process
-- CHECK-NEXT: wait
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
