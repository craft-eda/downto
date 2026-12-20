architecture a of e is
begin
  process
    package inner is
      constant k : integer := 3;
    end package inner;
    package body inner is
    end package body inner;
  begin
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ProcessStatement@31..202
-- CHECK: DeclarativePart@43..169
-- CHECK: PackageDeclaration@43..115
-- CHECK: DefiningName@51..56
-- CHECK: DeclarativePart@66..92
-- CHECK: ConstantDeclaration@66..92
-- CHECK: IdentifierList@75..76
-- CHECK: DefiningName@75..76
-- CHECK: SubtypeIndication@79..86
-- CHECK: SimpleName@79..86
-- CHECK: Literal@90..91
-- CHECK: ClosingName@109..114
-- CHECK: PackageBody@120..169
-- CHECK: DefiningName@133..138
-- CHECK: DeclarativePart@146..146
-- CHECK: ClosingName@163..168
-- CHECK: SequentialStatements@182..187
-- CHECK: WaitStatement@182..187
