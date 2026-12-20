architecture a of e is
begin
  process begin
    if a then null; end if done;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..87
-- CHECK-NEXT: IfStatement@49..77
-- CHECK-NEXT: IfBranch@49..64
-- CHECK-NEXT: If@49..51 if
-- CHECK-NEXT: SimpleName@52..53
-- CHECK-NEXT: Identifier@52..53 a
-- CHECK-NEXT: Then@54..58 then
-- CHECK-NEXT: SequentialStatements@59..64
-- CHECK-NEXT: NullStatement@59..64
-- CHECK-NEXT: Null@59..63 null
-- CHECK-NEXT: Semicolon@63..64 ;
-- CHECK-NEXT: End@65..68 end
-- CHECK-NEXT: If@69..71 if
-- CHECK-NEXT: ClosingName@72..76
-- CHECK-NEXT: Identifier@72..76 done
-- CHECK-NEXT: Semicolon@76..77 ;
-- CHECK-NEXT: WaitStatement@82..87
-- CHECK-NEXT: Wait@82..86 wait
-- CHECK-NEXT: Semicolon@86..87 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:72..76: error[DT0102]: closing label without a statement label
-- CHECK-NOT: error[
