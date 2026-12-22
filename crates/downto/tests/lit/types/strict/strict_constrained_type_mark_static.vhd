-- Under --strict, qualified expressions and type conversions whose type
-- mark denotes a static subtype report nothing where a static expression
-- is required (LRM 9.4.2 i, j): a scalar type, a constrained array
-- subtype, and a conversion to a scalar type.
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.n : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  attribute tag : integer;
  attribute tag of e : entity is integer'(3);
end;
architecture a of e is
  subtype s2 is string(1 to 2);
  attribute name : string;
  attribute name of a : architecture is s2'("ar");
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when integer(2.0) => null;
      when natural'(3) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
