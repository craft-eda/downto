architecture a of e is
begin
  process begin
    s <= release;
    s <= release in;
    p <= release out;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..115
-- CHECK-NEXT: SimpleReleaseAssignment@49..62
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: Release@54..61 release
-- CHECK-NEXT: Semicolon@61..62 ;
-- CHECK-NEXT: SimpleReleaseAssignment@67..83
-- CHECK-NEXT: SimpleName@67..68
-- CHECK-NEXT: Identifier@67..68 s
-- CHECK-NEXT: LessEqual@69..71 <=
-- CHECK-NEXT: Release@72..79 release
-- CHECK-NEXT: In@80..82 in
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: SimpleReleaseAssignment@88..105
-- CHECK-NEXT: SimpleName@88..89
-- CHECK-NEXT: Identifier@88..89 p
-- CHECK-NEXT: LessEqual@90..92 <=
-- CHECK-NEXT: Release@93..100 release
-- CHECK-NEXT: Out@101..104 out
-- CHECK-NEXT: Semicolon@104..105 ;
-- CHECK-NEXT: WaitStatement@110..115
-- CHECK-NEXT: Wait@110..114 wait
-- CHECK-NEXT: Semicolon@114..115 ;
