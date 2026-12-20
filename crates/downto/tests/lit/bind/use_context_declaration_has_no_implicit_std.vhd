-- The implicit `library std, work;` is not assumed in a context declaration
-- (LRM 13.2), so STD must be named by a library clause there.
-- RUN: not downto bind ctxs=ctx.vhd 2>&1 | FileCheck %s
-- CHECK: 19..22 std -> unresolved
-- CHECK: ctx.vhd:19..22: error[DT0200]: library std is not visible here
-- CHECK-NOT: error
-- FILE: ctx.vhd
context c is
  use std.textio.all;
end context;
