-- By default, a qualified expression whose type mark is not fully
-- constrained is classed by its operand where a static expression is
-- required, so a literal operand is locally static and nothing is
-- reported; --strict reports DT0903 instead.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.str : std.standard.string(1 to 2)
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
