-- Use clause prefixes in a declarative part must denote visible libraries or
-- packages (LRM 12.4): an undeclared name, a missing unit of a library, and a
-- package declared only after the clause are errors.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 53..60 nothing -> unresolved
-- CHECK: 77..82 nopkg -> unresolved
-- CHECK: 94..99 inner -> unresolved
-- CHECK: e.vhd:53..60: error[DT0206]: nothing is not declared
-- CHECK: e.vhd:77..82: error[DT0202]: nopkg is not declared in library work
-- CHECK: e.vhd:94..99: error[DT0213]: inner is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  use nothing.all;
  use work.nopkg.all;
  use inner.c;
  package inner is
    constant c : bit := '0';
  end package;
begin
end architecture;
