-- WORK may not appear in the items of a context declaration.
-- RUN: not downto units ctx.vhd 2>&1 | FileCheck %s
-- CHECK: ctx.vhd:41..45: error[DT0212]: a context declaration cannot refer to library WORK
-- CHECK-NEXT: ctx.vhd:53..57: error[DT0212]: a context declaration cannot refer to library WORK
-- FILE: ctx.vhd
package p is
end;
context c is
  library work;
  use work.p.all;
end context;
