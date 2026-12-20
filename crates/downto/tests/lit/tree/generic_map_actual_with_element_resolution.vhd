library ieee;
use ieee.std_logic_1164.all;
entity e is
  generic (type t);
end;
architecture a of e is
begin
end;
library ieee;
use ieee.std_logic_1164.all;
entity top is end;
architecture a of top is
begin
  u: entity work.e generic map (t => (resolved) std_ulogic_vector);
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: GenericMapAspect@226..273
-- CHECK-NEXT: Generic@226..233 generic
-- CHECK-NEXT: Map@234..237 map
-- CHECK-NEXT: AssociationList@238..273
-- CHECK-NEXT: LeftParen@238..239 (
-- CHECK-NEXT: AssociationElement@239..272
-- CHECK-NEXT: Formal@239..240
-- CHECK-NEXT: SimpleName@239..240
-- CHECK-NEXT: Identifier@239..240 t
-- CHECK-NEXT: Arrow@241..243 =>
-- CHECK-NEXT: SubtypeIndication@244..272
-- CHECK-NEXT: ResolutionIndication@244..254
-- CHECK-NEXT: LeftParen@244..245 (
-- CHECK-NEXT: ArrayElementResolution@245..253
-- CHECK-NEXT: ResolutionIndication@245..253
-- CHECK-NEXT: SimpleName@245..253
-- CHECK-NEXT: Identifier@245..253 resolved
-- CHECK-NEXT: RightParen@253..254 )
-- CHECK-NEXT: SimpleName@255..272
-- CHECK-NEXT: Identifier@255..272 std_ulogic_vector
-- CHECK-NEXT: RightParen@272..273 )
