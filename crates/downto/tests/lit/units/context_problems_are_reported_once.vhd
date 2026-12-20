-- Errors inside a context declaration are reported at the declaration, not at each reference.
-- RUN: not downto units ctx.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: ctx.vhd:38..44: error[DT0202]: no design unit lib.absent
-- CHECK-NOT: error
-- FILE: ctx.vhd
context c is
  library lib;
  use lib.absent.all;
end context;
-- FILE: u.vhd
context work.c;
entity u is
end;
