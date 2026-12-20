entity e is
  port (y : out bit);
begin
  y <= '1';
end entity;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@42..51
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@42..51
-- CHECK-NEXT: SimpleName@42..43
-- CHECK-NEXT: Identifier@42..43 y
-- CHECK-NEXT: LessEqual@44..46 <=
-- CHECK-NEXT: Waveform@47..50
-- CHECK-NEXT: WaveformElement@47..50
-- CHECK-NEXT: Literal@47..50
-- CHECK-NEXT: CharacterLiteral@47..50 '1'
-- CHECK-NEXT: Semicolon@50..51 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:42..43: error[DT0109]: statement is not allowed in an entity statement part
-- CHECK-NOT: error[
