architecture a of e is
  sequence s is {req; ack[*2]; done};
  property p is always s |=> idle;
  signal x : bit;
begin
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: DeclarativePart@25..113
-- CHECK-NEXT: PslDeclaration@25..60
-- CHECK-NEXT: Sequence@25..33 sequence
-- CHECK-NEXT: Identifier@34..35 s
-- CHECK-NEXT: Is@36..38 is
-- CHECK-NEXT: LeftBrace@39..40 {
-- CHECK-NEXT: Identifier@40..43 req
-- CHECK-NEXT: Semicolon@43..44 ;
-- CHECK-NEXT: Identifier@45..48 ack
-- CHECK-NEXT: LeftBracket@48..49 [
-- CHECK-NEXT: Star@49..50 *
-- CHECK-NEXT: DecimalLiteral@50..51 2
-- CHECK-NEXT: RightBracket@51..52 ]
-- CHECK-NEXT: Semicolon@52..53 ;
-- CHECK-NEXT: Identifier@54..58 done
-- CHECK-NEXT: RightBrace@58..59 }
-- CHECK-NEXT: Semicolon@59..60 ;
-- CHECK-NEXT: PslDeclaration@63..95
-- CHECK-NEXT: Property@63..71 property
-- CHECK-NEXT: Identifier@72..73 p
-- CHECK-NEXT: Is@74..76 is
-- CHECK-NEXT: Identifier@77..83 always
-- CHECK-NEXT: Identifier@84..85 s
-- CHECK-NEXT: Bar@86..87 |
-- CHECK-NEXT: Arrow@87..89 =>
-- CHECK-NEXT: Identifier@90..94 idle
-- CHECK-NEXT: Semicolon@94..95 ;
-- CHECK-NEXT: SignalDeclaration@98..113
-- CHECK-NEXT: Signal@98..104 signal
-- CHECK-NEXT: IdentifierList@105..106
-- CHECK-NEXT: DefiningName@105..106
-- CHECK-NEXT: Identifier@105..106 x
-- CHECK-NEXT: Colon@107..108 :
-- CHECK-NEXT: SubtypeIndication@109..112
-- CHECK-NEXT: SimpleName@109..112
-- CHECK-NEXT: Identifier@109..112 bit
-- CHECK-NEXT: Semicolon@112..113 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:25..33: error[DT0108]: PSL declarations are not supported yet
-- CHECK: input.vhd:63..71: error[DT0108]: PSL declarations are not supported yet
-- CHECK-NOT: error[
