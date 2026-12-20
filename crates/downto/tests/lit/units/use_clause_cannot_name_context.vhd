-- Context declarations are referenced with `context`, not used.
-- RUN: not downto units c.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0204]: work.c is a context, expected a package
-- FILE: c.vhd
context c is
end context;
-- FILE: u.vhd
use work.c.all;
entity u is
end;
