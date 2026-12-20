configuration cfg of top is
  use work.all;
  for rtl
    for u1 : comp use entity work.leaf(rtl); end for;
    for g(0)
      for all : comp use open; end for;
    end for;
  end for;
end configuration cfg;
entity e is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConfigurationDeclaration@0..207
-- CHECK-NEXT: Configuration@0..13 configuration
-- CHECK-NEXT: DefiningName@14..17
-- CHECK: Of@18..20 of
-- CHECK-NEXT: SimpleName@21..24
-- CHECK: Is@25..27 is
-- CHECK-NEXT: OpaqueConfiguration@30..184
-- CHECK: End@185..188 end
-- CHECK-NEXT: Configuration@189..202 configuration
-- CHECK-NEXT: ClosingName@203..206
-- CHECK: Semicolon@206..207 ;
-- CHECK: EntityDeclaration@208..224
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
