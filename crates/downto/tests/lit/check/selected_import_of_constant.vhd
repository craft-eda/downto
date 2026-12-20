package q is
  type T is range 0 to 3;
  constant k : T := 2;
end;
library work;
use work.q.k;
package r is
  constant m : integer := k;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 59..60 Literal : T@20
-- CHECK: input.vhd:134..135: error[DT0302]
-- CHECK-NEXT: input.vhd:20..21: note: candidate result type declared here
