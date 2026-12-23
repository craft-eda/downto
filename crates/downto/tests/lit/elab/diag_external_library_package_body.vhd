-- A package is elaborated before the first block that references it, and
-- before it each package its declaration or its body references, the body
-- deferred at most until the declarations of the packages it depends on are
-- elaborated (LRM 14.2). Package pa is referenced only from the body of
-- pb, which u2 uses: pa is elaborated at the start of u2, before u1, so the
-- name in pa is read before its object is elaborated, although u3, which
-- uses pa directly, comes after u1.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u2: work.userb(a)
-- CHECK-NEXT:   u1: work.cell(a)
-- CHECK-NEXT:     generic c : integer = 1
-- CHECK-NEXT:   u3: work.usera(a)
-- CHECK-NEXT: t.vhd:41..75: error[DT0465]: c at :top:u1:c is not yet elaborated where the external name is read during elaboration: the package is elaborated at the start of :top:u2, which uses it (LRM 14.2) (in package @work.pa)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pa is
  constant ka : integer := << constant .top.u1.c : integer >>;
end package;
package pb is
  function f return integer;
end package;
package body pb is
  function f return integer is
  begin
    return work.pa.ka;
  end function;
end package body;
entity cell is generic (c : integer := 1); end entity;
architecture a of cell is begin end architecture;
use work.pb.all;
entity userb is end entity;
architecture a of userb is begin end architecture;
use work.pa.all;
entity usera is end entity;
architecture a of usera is begin end architecture;
entity top is end entity;
architecture rtl of top is
begin
  u2 : entity work.userb;
  u1 : entity work.cell;
  u3 : entity work.usera;
end architecture;
