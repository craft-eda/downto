-- A choice of a case statement must be locally static (LRM 10.9). An
-- operator that the design declares is not one LRM 9.4.2 e makes locally
-- static, and the message says so; the predefined negation of the same
-- type is locally static.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:293..306: error[DT0386]: this choice is only globally static, as operator "+" is user-declared, not predefined or of a static IEEE package: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: DT0
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
  function "+"(a, b : t) return t;
end;
package body p is
  function "+"(a, b : t) return t is
  begin
    return a;
  end;
end;
use work.p.all;
entity e is
end;
architecture a of e is
begin
  process
    variable v : t;
  begin
    case v is
      when t'(1) + t'(2) => null;
      when -t'(3) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
