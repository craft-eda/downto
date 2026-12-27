-- A function of the user is a callee, whatever its name. An explicit
-- declaration hides the predefined operation or the one of a package only
-- where it is visible: by a use clause in one block, by its own declaration in
-- another. Where two use clauses make both visible, the result type tells
-- (DS-11, LRM 4.5.3, 12.3, 12.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: i1 <= (a + b) : type {{[0-9]+}}
-- CHECK: m1 <= (v ?= w) : type {{[0-9]+}}
-- CHECK: t1 <= ieee.std_logic_1164.rising_edge[ieee.std_logic_1164.std_ulogic return std.standard.boolean](c) : type {{[0-9]+}}
-- CHECK: i2 <= subprogram 0(a, b) : type {{[0-9]+}}
-- CHECK: i3 <= (a + b) : type {{[0-9]+}}
-- CHECK: m2 <= subprogram 1(v, w) : type {{[0-9]+}}
-- CHECK: t2 <= subprogram 2(c) : type {{[0-9]+}}
-- CHECK: u1 <= ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned](u, u) as type {{[0-9]+}}
-- CHECK: v1 <= subprogram 3(u, u) as type {{[0-9]+}}
-- CHECK: i4 <= subprogram 4(a, b) : type {{[0-9]+}}
-- CHECK: subprogram 0: function work.mine."+"[std.standard.integer, std.standard.integer return std.standard.integer] return type {{[0-9]+}}
-- CHECK: return value l
-- CHECK: subprogram 1: function work.mine."?="[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] return type {{[0-9]+}}
-- CHECK: return value '1'
-- CHECK: subprogram 2: function work.mine.rising_edge[ieee.std_logic_1164.std_ulogic return std.standard.boolean] return type {{[0-9]+}}
-- CHECK: return value (s = '1') : type {{[0-9]+}}
-- CHECK: subprogram 3: function work.mine."+"[ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned return ieee.std_logic_1164.std_ulogic_vector] return type {{[0-9]+}}
-- CHECK: return value "0000" (0 to 3)
-- CHECK: subprogram 4: function work.top(rtl).own."+"[std.standard.integer, std.standard.integer return std.standard.integer] return type {{[0-9]+}} in block 2
-- CHECK: return value r
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all, ieee.numeric_std.all;
package mine is
  function "+"(l, r : integer) return integer;
  function "?="(l, r : std_ulogic_vector) return std_ulogic;
  function rising_edge(signal s : std_ulogic) return boolean;
  function "+"(l, r : unsigned) return std_ulogic_vector;
end package;
package body mine is
  function "+"(l, r : integer) return integer is
  begin
    return l;
  end function;
  function "?="(l, r : std_ulogic_vector) return std_ulogic is
  begin
    return '1';
  end function;
  function rising_edge(signal s : std_ulogic) return boolean is
  begin
    return s = '1';
  end function;
  function "+"(l, r : unsigned) return std_ulogic_vector is
  begin
    return "0000";
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all, ieee.numeric_std.all;
entity top is
  port (a, b : in integer; v, w : in std_ulogic_vector(3 downto 0);
        c : in std_ulogic; u : in unsigned(3 downto 0));
end entity;
architecture rtl of top is
  signal i1, i2, i3, i4 : integer;
  signal m1, m2 : std_ulogic;
  signal t1, t2 : boolean;
  signal u1 : unsigned(3 downto 0);
  signal v1 : std_ulogic_vector(3 downto 0);
begin
  i1 <= a + b;
  m1 <= v ?= w;
  t1 <= rising_edge(c);
  used : block
    use work.mine.all;
  begin
    i2 <= a + b;
    i3 <= std.standard."+"(a, b);
    m2 <= v ?= w;
    t2 <= work.mine.rising_edge(c);
    u1 <= u + u;
    v1 <= u + u;
  end block;
  own : block
    function "+"(l, r : integer) return integer is
    begin
      return r;
    end function;
  begin
    i4 <= a + b;
  end block;
end architecture;
