-- A declaration is no homograph of itself, since homographs denote different
-- named entities (LRM 12.3). So a subprogram that is directly visible stays so
-- where a use clause names it too (12.4 a), and an instantiation can name it.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: g(true) : std.standard.integer via work.before(body).g
-- CHECK: g(true) : std.standard.integer via work.e(a).p.g
-- CHECK: g(true) : std.standard.integer via work.inside(body).g
-- CHECK: g('1') : std.standard.integer via work.marked(body).g
-- CHECK: pg(true) : procedure via work.procedures(body).pg
-- CHECK: g(true) : std.standard.integer via work.regions(body).outer.g
-- CHECK: g(true) : std.standard.integer via work.regions(body).nested.g
-- CHECK-NOT: error
-- FILE: t.vhd
package before is
  function f generic (type t) parameter (x : t) return integer;
  function f (x : bit) return integer;
end package;
use work.before.all;
package body before is
  function g is new f generic map (boolean);
  constant c : integer := g(true);
  function f generic (type t) parameter (x : t) return integer is
  begin
    return 1;
  end function;
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
end package body;
package inside is
  function f generic (type t) parameter (x : t) return integer;
  function f (x : bit) return integer;
end package;
package body inside is
  use work.inside.all;
  function g is new f generic map (boolean);
  constant c : integer := g(true);
  function f generic (type t) parameter (x : t) return integer is
  begin
    return 1;
  end function;
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
end package body;
package regions is
  function f generic (type t) parameter (x : t) return integer;
  function f (x : bit) return integer;
end package;
use work.regions.all;
package body regions is
  function outer return integer is
    function g is new f generic map (boolean);
  begin
    return g(true);
  end function;
  package nested is
    function g is new f generic map (boolean);
    constant c : integer := g(true);
  end package;
  function f generic (type t) parameter (x : t) return integer is
  begin
    return 1;
  end function;
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
end package body;
package marked is
  type t is (a, b);
  function f generic (type t) parameter (x : t) return integer;
  function f (x : t) return integer;
end package;
use work.marked.all;
package body marked is
  function g is new f [t return integer] generic map (bit);
  constant c : integer := g('1');
  function f generic (type t) parameter (x : t) return integer is
  begin
    return 1;
  end function;
  function f (x : t) return integer is
  begin
    return 2;
  end function;
end package body;
entity e is
end entity;
architecture a of e is
  package p is
    function f generic (type t) parameter (x : t) return integer;
    function f (x : bit) return integer;
  end package;
  package body p is
    use p.all;
    function g is new f generic map (boolean);
    constant c : integer := g(true);
    function f generic (type t) parameter (x : t) return integer is
    begin
      return 1;
    end function;
    function f (x : bit) return integer is
    begin
      return 2;
    end function;
  end package body;
begin
end architecture;
package procedures is
  procedure f generic (type t) parameter (x : t);
  procedure f (x : bit);
end package;
use work.procedures.all;
package body procedures is
  procedure pg is new f generic map (boolean);
  procedure caller is
  begin
    pg(true);
  end procedure;
  procedure f generic (type t) parameter (x : t) is
  begin
  end procedure;
  procedure f (x : bit) is
  begin
  end procedure;
end package body;
