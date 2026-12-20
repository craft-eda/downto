configuration c of e is
  for rtl
    for g(1)
    end for;
  end for;
  end for;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConfigurationDeclaration@0..86
-- CHECK-NEXT: Configuration@0..13 configuration
-- CHECK-NEXT: DefiningName@14..15
-- CHECK-NEXT: Identifier@14..15 c
-- CHECK-NEXT: Of@16..18 of
-- CHECK-NEXT: SimpleName@19..20
-- CHECK-NEXT: Identifier@19..20 e
-- CHECK-NEXT: Is@21..23 is
-- CHECK-NEXT: DeclarativePart@26..26
-- CHECK-NEXT: BlockConfiguration@26..70
-- CHECK-NEXT: For@26..29 for
-- CHECK-NEXT: BlockSpecification@30..33
-- CHECK-NEXT: SimpleName@30..33
-- CHECK-NEXT: Identifier@30..33 rtl
-- CHECK-NEXT: BlockConfiguration@38..59
-- CHECK-NEXT: For@38..41 for
-- CHECK-NEXT: BlockSpecification@42..46
-- CHECK-NEXT: SimpleName@42..43
-- CHECK-NEXT: Identifier@42..43 g
-- CHECK-NEXT: LeftParen@43..44 (
-- CHECK-NEXT: Literal@44..45
-- CHECK-NEXT: DecimalLiteral@44..45 1
-- CHECK-NEXT: RightParen@45..46 )
-- CHECK-NEXT: End@51..54 end
-- CHECK-NEXT: For@55..58 for
-- CHECK-NEXT: Semicolon@58..59 ;
-- CHECK-NEXT: End@62..65 end
-- CHECK-NEXT: For@66..69 for
-- CHECK-NEXT: Semicolon@69..70 ;
-- CHECK-NEXT: Error@73..81
-- CHECK-NEXT: End@73..76 end
-- CHECK-NEXT: For@77..80 for
-- CHECK-NEXT: Semicolon@80..81 ;
-- CHECK-NEXT: End@82..85 end
-- CHECK-NEXT: Semicolon@85..86 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:73..76: error[DT0101]: 'end for' closes no open block configuration
-- CHECK-NOT: error[
