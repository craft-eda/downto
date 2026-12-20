-- Without --bodies only item trees and declaration expressions are printed.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label p process
-- CHECK-NEXT: process p
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end;
architecture a of e is
begin
  p : process begin wait; end process;
end;
