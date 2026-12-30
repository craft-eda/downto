-- A function of a package, named by a use clause in the context clause of
-- the package's body, is one candidate there: a declaration is no homograph
-- of itself (LRM 12.3, 12.4, 12.5). A function of another package with
-- another profile is a further candidate, and one with the same profile is
-- hidden (LRM 12.4 a).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: f('1') : std.standard.integer via work.inside.f
-- CHECK: f(true) : std.standard.integer via work.q.f
-- CHECK: f('1') : std.standard.integer via work.p.f
-- CHECK: f(true) : std.standard.integer via work.q.f
-- CHECK-NOT: error
-- FILE: t.vhd
package q is
  function f (x : bit) return integer;
  function f (x : boolean) return integer;
end package;
package p is
  function f (x : bit) return integer;
end package;
use work.p.f, work.q.f;
package body p is
  constant c : integer := f('1');
  constant d : integer := f(true);
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
end package body;
package inside is
  function f (x : bit) return integer;
end package;
package body inside is
  use work.inside.f, work.q.all;
  constant c : integer := f('1');
  constant d : integer := f(true);
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
end package body;
