entity e is end;
architecture a of e is
  signal c : boolean;
begin
  process
  begin
    if c then
      loop end case; end loop; end case;
      loop end case; end loop; end case;
    end if;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@90..203
-- CHECK-NEXT: IfStatement@90..193
-- CHECK-NEXT: IfBranch@90..181
-- CHECK-NEXT: If@90..92 if
-- CHECK-NEXT: SimpleName@93..94
-- CHECK-NEXT: Identifier@93..94 c
-- CHECK-NEXT: Then@95..99 then
-- CHECK-NEXT: SequentialStatements@106..181
-- CHECK-NEXT: LoopStatement@106..130
-- CHECK-NEXT: Loop@106..110 loop
-- CHECK-NEXT: SequentialStatements@111..120
-- CHECK-NEXT: Error@111..120
-- CHECK-NEXT: End@111..114 end
-- CHECK-NEXT: Case@115..119 case
-- CHECK-NEXT: Semicolon@119..120 ;
-- CHECK-NEXT: End@121..124 end
-- CHECK-NEXT: Loop@125..129 loop
-- CHECK-NEXT: Semicolon@129..130 ;
-- CHECK-NEXT: Error@131..140
-- CHECK-NEXT: End@131..134 end
-- CHECK-NEXT: Case@135..139 case
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: LoopStatement@147..171
-- CHECK-NEXT: Loop@147..151 loop
-- CHECK-NEXT: SequentialStatements@152..161
-- CHECK-NEXT: Error@152..161
-- CHECK-NEXT: End@152..155 end
-- CHECK-NEXT: Case@156..160 case
-- CHECK-NEXT: Semicolon@160..161 ;
-- CHECK-NEXT: End@162..165 end
-- CHECK-NEXT: Loop@166..170 loop
-- CHECK-NEXT: Semicolon@170..171 ;
-- CHECK-NEXT: Error@172..181
-- CHECK-NEXT: End@172..175 end
-- CHECK-NEXT: Case@176..180 case
-- CHECK-NEXT: Semicolon@180..181 ;
-- CHECK-NEXT: End@186..189 end
-- CHECK-NEXT: If@190..192 if
-- CHECK-NEXT: Semicolon@192..193 ;
-- CHECK-NEXT: WaitStatement@198..203
-- CHECK-NEXT: Wait@198..202 wait
-- CHECK-NEXT: Semicolon@202..203 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:111..114: error[DT0101]: 'end' closes no open statement
-- CHECK: input.vhd:131..134: error[DT0101]: 'end' closes no open statement
-- CHECK: input.vhd:152..155: error[DT0101]: 'end' closes no open statement
-- CHECK: input.vhd:172..175: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
