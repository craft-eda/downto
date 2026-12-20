architecture a of e is
begin
  process begin
    if a then null; end loop;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..84
-- CHECK-NEXT: IfStatement@49..74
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
-- CHECK-NEXT: Error@69..73
-- CHECK-NEXT: Loop@69..73 loop
-- CHECK-NEXT: Semicolon@73..74 ;
-- CHECK-NEXT: WaitStatement@79..84
-- CHECK-NEXT: Wait@79..83 wait
-- CHECK-NEXT: Semicolon@83..84 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:69..73: error[DT0101]: closing reserved word does not match the construct
-- CHECK-NOT: error[
