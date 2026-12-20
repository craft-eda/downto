architecture a of e is
begin
  assume always stable(cfg);
  c1: cover {req; ack};
  restrict {rst; not rst[*]};
  fairness ack;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..127
-- CHECK-NEXT: PslDirective@31..57
-- CHECK-NEXT: Assume@31..37 assume
-- CHECK-NEXT: Identifier@38..44 always
-- CHECK-NEXT: Identifier@45..51 stable
-- CHECK-NEXT: LeftParen@51..52 (
-- CHECK-NEXT: Identifier@52..55 cfg
-- CHECK-NEXT: RightParen@55..56 )
-- CHECK-NEXT: Semicolon@56..57 ;
-- CHECK-NEXT: PslDirective@60..81
-- CHECK-NEXT: Label@60..63
-- CHECK-NEXT: DefiningName@60..62
-- CHECK-NEXT: Identifier@60..62 c1
-- CHECK-NEXT: Colon@62..63 :
-- CHECK-NEXT: Cover@64..69 cover
-- CHECK-NEXT: LeftBrace@70..71 {
-- CHECK-NEXT: Identifier@71..74 req
-- CHECK-NEXT: Semicolon@74..75 ;
-- CHECK-NEXT: Identifier@76..79 ack
-- CHECK-NEXT: RightBrace@79..80 }
-- CHECK-NEXT: Semicolon@80..81 ;
-- CHECK-NEXT: PslDirective@84..111
-- CHECK-NEXT: Restrict@84..92 restrict
-- CHECK-NEXT: LeftBrace@93..94 {
-- CHECK-NEXT: Identifier@94..97 rst
-- CHECK-NEXT: Semicolon@97..98 ;
-- CHECK-NEXT: Not@99..102 not
-- CHECK-NEXT: Identifier@103..106 rst
-- CHECK-NEXT: LeftBracket@106..107 [
-- CHECK-NEXT: Star@107..108 *
-- CHECK-NEXT: RightBracket@108..109 ]
-- CHECK-NEXT: RightBrace@109..110 }
-- CHECK-NEXT: Semicolon@110..111 ;
-- CHECK-NEXT: PslDirective@114..127
-- CHECK-NEXT: Fairness@114..122 fairness
-- CHECK-NEXT: Identifier@123..126 ack
-- CHECK-NEXT: Semicolon@126..127 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..37: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:64..69: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:84..92: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:114..122: error[DT0108]: PSL directives are not supported yet
-- CHECK-NOT: error[
