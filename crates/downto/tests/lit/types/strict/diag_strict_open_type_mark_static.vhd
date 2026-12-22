-- Under --strict, a qualified expression or a conversion with a type
-- mark that is not fully constrained is DT0903 where a static expression is
-- required: LRM 9.4.2 i, j and 9.4.3 n, o ask for a static subtype, and
-- an unconstrained array subtype is not one. A locally static subtype
-- such as s2 reports nothing.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.str : std.standard.string(1 to 2)
-- CHECK-NEXT: t.vhd:71..85: error[DT0903]: the value of this attribute specification is locally static only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand, as string is not a static subtype; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM 7.2, 9.4.2)
-- CHECK-NEXT: t.vhd:291..304: error[DT0903]: this choice is locally static only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand, as string is not a static subtype; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  attribute tag : string;
  attribute tag of e : entity is string'("top");
end;
architecture a of e is
  subtype s2 is string(1 to 2);
  attribute tag of a : architecture is s2'("ar");
begin
  process
    variable str : string(1 to 2) := "ab";
  begin
    case str is
      when string'("ab") => null;
      when s2'("cd") => null;
      when others => null;
    end case;
    wait;
  end process;
end;
