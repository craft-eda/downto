architecture a of e is
begin
  assert always (req -> next ack);
  p1: assert never (a and b) report "both";
  assert always a until b;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..134
-- CHECK-NEXT: PslDirective@31..63
-- CHECK-NEXT: Assert@31..37 assert
-- CHECK-NEXT: Identifier@38..44 always
-- CHECK-NEXT: LeftParen@45..46 (
-- CHECK-NEXT: Identifier@46..49 req
-- CHECK-NEXT: Minus@50..51 -
-- CHECK-NEXT: Greater@51..52 >
-- CHECK-NEXT: Next@53..57 next
-- CHECK-NEXT: Identifier@58..61 ack
-- CHECK-NEXT: RightParen@61..62 )
-- CHECK-NEXT: Semicolon@62..63 ;
-- CHECK-NEXT: PslDirective@66..107
-- CHECK-NEXT: Label@66..69
-- CHECK-NEXT: DefiningName@66..68
-- CHECK-NEXT: Identifier@66..68 p1
-- CHECK-NEXT: Colon@68..69 :
-- CHECK-NEXT: Assert@70..76 assert
-- CHECK-NEXT: Identifier@77..82 never
-- CHECK-NEXT: LeftParen@83..84 (
-- CHECK-NEXT: Identifier@84..85 a
-- CHECK-NEXT: And@86..89 and
-- CHECK-NEXT: Identifier@90..91 b
-- CHECK-NEXT: RightParen@91..92 )
-- CHECK-NEXT: Report@93..99 report
-- CHECK-NEXT: StringLiteral@100..106 "both"
-- CHECK-NEXT: Semicolon@106..107 ;
-- CHECK-NEXT: PslDirective@110..134
-- CHECK-NEXT: Assert@110..116 assert
-- CHECK-NEXT: Identifier@117..123 always
-- CHECK-NEXT: Identifier@124..125 a
-- CHECK-NEXT: Until@126..131 until
-- CHECK-NEXT: Identifier@132..133 b
-- CHECK-NEXT: Semicolon@133..134 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..37: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:70..76: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:110..116: error[DT0108]: PSL directives are not supported yet
-- CHECK-NOT: error[
