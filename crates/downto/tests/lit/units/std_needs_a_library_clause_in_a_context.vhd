-- STD is not implicitly visible inside a context declaration (LRM 13.2).
-- RUN: not downto units --assume-lib std ctx.vhd 2>&1 | FileCheck %s
-- CHECK: work.bad context
-- CHECK-NEXT: work.good context
-- CHECK-NEXT: deps std.textio
-- CHECK: ctx.vhd:21..24: error[DT0200]: library std is not visible here
-- CHECK-NOT: error
-- FILE: ctx.vhd
context bad is
  use std.textio.all;
end context;
context good is
  library std;
  use std.textio.all;
end context;
