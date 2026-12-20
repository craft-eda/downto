-- A prefix that is not a visible library, after a use clause that selects
-- from a library unit, is left to name resolution: a package nested two
-- levels deep is reached without DT0200, and the unit depends only on the
-- library unit the earlier clause names.
-- RUN: downto units outer.vhd user.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.outer package outer.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.user entity user.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.outer
-- CHECK-NEXT: order work.outer
-- CHECK-NEXT: order work.user
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package deep_host is
    package deeper is
      constant d : integer := 4;
    end package;
  end package;
end package;
-- FILE: user.vhd
use work.outer.deep_host;
use deep_host.deeper;
use deeper.all;
entity user is end;
