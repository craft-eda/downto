-- A prefix that no library clause or use clause makes visible is still
-- DT0200 after a use clause that selects from a package.
-- RUN: not downto units outer.vhd user.vhd 2>&1 | FileCheck %s
-- CHECK: user.vhd:26..32: error[DT0200]: library nosuch is not visible here
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
-- FILE: user.vhd
use work.outer.inner;
use nosuch.all;
entity user is end;
