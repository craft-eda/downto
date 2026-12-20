package q is
  constant k : integer := 2;
end;
package q2 is
  constant k : integer := 3;
end;
use work.q.all;
use work.q2.all;
package r is
  constant m : integer := k;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: Unresolved : integer
-- CHECK: error[DT0207]: ambiguous reference
