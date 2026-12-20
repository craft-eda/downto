-- A prefix that no earlier use clause could make visible is DT0200: naming
-- a library unit itself, without a suffix or `all`, makes no member
-- visible.
-- RUN: not downto units outer.vhd user.vhd 2>&1 | FileCheck %s
-- CHECK: user.vhd:20..26: error[DT0200]: nosuch is not visible in a context clause
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
-- FILE: user.vhd
use work.outer;
use nosuch.all;
entity user is end;
