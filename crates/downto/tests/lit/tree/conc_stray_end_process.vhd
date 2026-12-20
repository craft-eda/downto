architecture a of e is
begin
  y <= a;
  end process;
  z <= b;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..63
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@31..38
-- CHECK-NEXT: SimpleName@31..32
-- CHECK-NEXT: Identifier@31..32 y
-- CHECK-NEXT: LessEqual@33..35 <=
-- CHECK-NEXT: Waveform@36..37
-- CHECK-NEXT: WaveformElement@36..37
-- CHECK-NEXT: SimpleName@36..37
-- CHECK-NEXT: Identifier@36..37 a
-- CHECK-NEXT: Semicolon@37..38 ;
-- CHECK-NEXT: Error@41..53
-- CHECK-NEXT: End@41..44 end
-- CHECK-NEXT: Process@45..52 process
-- CHECK-NEXT: Semicolon@52..53 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@56..63
-- CHECK-NEXT: SimpleName@56..57
-- CHECK-NEXT: Identifier@56..57 z
-- CHECK-NEXT: LessEqual@58..60 <=
-- CHECK-NEXT: Waveform@61..62
-- CHECK-NEXT: WaveformElement@61..62
-- CHECK-NEXT: SimpleName@61..62
-- CHECK-NEXT: Identifier@61..62 b
-- CHECK-NEXT: Semicolon@62..63 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:41..44: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
