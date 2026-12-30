-- What an uninstantiated package declares is not visible outside it (LRM
-- 4.7, 12.3 f), so a use clause there cannot select from a package nested in
-- it. Inside it can, as the prefix of the whole name denotes the nested
-- package, which is an ordinary one (LRM 12.3, 12.4).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: h -> unresolved
-- CHECK: h -> unresolved
-- CHECK: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NEXT: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package g is
    generic (n : integer);
    package h is
      constant k : integer := n;
    end package;
    use g.h.k;
    constant z : integer := k;
  end package;
  use g.h.k;
  use a.g.h.all;
begin
end architecture;
