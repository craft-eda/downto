entity e is end;
architecture a of e is
  signal s, x, c : bit;
begin
  if c = '1' then
    s <= x;
  end if;
  s <= c;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@72..119
-- CHECK-NEXT: Error@72..109
-- CHECK-NEXT: If@72..74 if
-- CHECK-NEXT: Identifier@75..76 c
-- CHECK-NEXT: Equal@77..78 =
-- CHECK-NEXT: CharacterLiteral@79..82 '1'
-- CHECK-NEXT: Then@83..87 then
-- CHECK-NEXT: Identifier@92..93 s
-- CHECK-NEXT: LessEqual@94..96 <=
-- CHECK-NEXT: Identifier@97..98 x
-- CHECK-NEXT: Semicolon@98..99 ;
-- CHECK-NEXT: End@102..105 end
-- CHECK-NEXT: If@106..108 if
-- CHECK-NEXT: Semicolon@108..109 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@112..119
-- CHECK-NEXT: SimpleName@112..113
-- CHECK-NEXT: Identifier@112..113 s
-- CHECK-NEXT: LessEqual@114..116 <=
-- CHECK-NEXT: Waveform@117..118
-- CHECK-NEXT: WaveformElement@117..118
-- CHECK-NEXT: SimpleName@117..118
-- CHECK-NEXT: Identifier@117..118 c
-- CHECK-NEXT: Semicolon@118..119 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:72..74: error[DT0101]: a sequential statement is not allowed in a concurrent statement part
-- CHECK-NOT: error[
