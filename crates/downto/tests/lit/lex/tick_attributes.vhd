-- RUN: downto lex %s | FileCheck %s
-- After a name, `)`, `]` or `all` an apostrophe introduces an attribute.
process (clk) begin
  if clk'event and clk = '1' then
    for i in q'range loop
      n := f(x)'left + p.all'length + v(1)'high + \sig\'length;
    end loop;
  end if;
end process;
-- CHECK: If if
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier clk
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier event
-- CHECK: Equal =
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: CharacterLiteral '1'
-- CHECK: Identifier q
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Range range
-- CHECK: RightParen )
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier left
-- CHECK: All all
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier length
-- CHECK: RightParen )
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier high
-- CHECK: ExtendedIdentifier \sig\
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier length
