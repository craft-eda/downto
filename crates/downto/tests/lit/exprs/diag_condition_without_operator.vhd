-- An INTEGER condition is neither BOOLEAN nor converted by a visible
-- "??" (LRM 9.2.9); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 97..98 i : std.standard.integer
-- CHECK-NEXT: 118..119 i : error
-- CHECK-NEXT: 131..132 o : std.standard.bit
-- CHECK-NEXT: 136..139 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:118..119: error[DT0302]: a condition of type integer is neither BOOLEAN nor has a condition operator
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal i : integer;
  signal o : bit;
begin
  process (i) is
  begin
    if i then
      o <= '1';
    end if;
  end process;
end;
