-- A composite variable has one more name in a call where the actual leads to it
-- through an alias, a conversion or a qualified expression, or through several of them
-- (WS-9, LRM 4.2.2.2, 6.6.2, 9.3.5, 9.3.6). The parameter can be the variable itself or
-- a copy, so a call that assigns to the variable is refused. An actual that denotes
-- another part of the variable, or is a value of its own, has an item. An alias with an
-- index range of its own is no actual of mode `out` or `inout` in this version.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 18 : type 18 = ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](type 18'(v(3 downto 2))) as type 18
-- CHECK-NEXT: process aliased in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(0)
-- CHECK-NEXT: process other in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: two parameters are associated with the same variable, so that the result depends on how they are passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(1)
-- CHECK-NEXT: process other_first in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: two parameters are associated with the same variable, so that the result depends on how they are passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(2)
-- CHECK-NEXT: process converted in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: u(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(3)
-- CHECK-NEXT: process qualified in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(4)
-- CHECK-NEXT: process parenthesised in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(5)
-- CHECK-NEXT: process alias_of_alias in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(6)
-- CHECK-NEXT: process slice_of_alias in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(7)
-- CHECK-NEXT: process alias_of_slice in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(8)
-- CHECK-NEXT: process element_of_alias in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: r(0)(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(9)
-- CHECK-NEXT: process all_of_them in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(10)
-- CHECK-NEXT: process of_a_parameter in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(11)
-- CHECK-NEXT: process of_mode_in in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: t(3) is also a parameter of the call, so that the result depends on how that is passed (LRM 4.2.2.2)
-- CHECK-NEXT: without item: y(12)
-- CHECK-NEXT: process beside in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y(13) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(2 downto 0) as type 17(1)
-- CHECK-NEXT: process a_value in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y(14) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: type 4'(ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]((3 => v(3), 2 downto 0 => v(2 downto 0)) as type 6))(3)
-- CHECK-NEXT: process target in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a variable parameter with an actual of this form is not lowered by this version of the stage
-- CHECK-NEXT: without item: y(15)
-- CHECK-NEXT: process parts in block 0 at t.vhd:{{[0-9.]+}}: items 2, 3
-- CHECK-NEXT: item 2: assign y(16) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 18(0)
-- CHECK-NEXT: item 3: assign y(17) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](expr 18 as type 18) as type 18 as type 12(3)
-- CHECK-NEXT: process chosen in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign y(18) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]((v, v, v)(0 to 1)(1)) as type 4(0)
-- CHECK-NEXT: sources of y: item 0, item 1, item 2, item 3, item 4, process 0, process 1, process 2, process 3, process 4, process 5, process 6, process 7, process 8, process 9, process 10, process 11, process 12, process 15; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  port (v : in std_logic_vector(3 downto 0); y : out std_logic_vector(0 to 18));
end entity;
architecture rtl of top is
  subtype slv4 is std_logic_vector(3 downto 0);
  type rows is array (natural range <>) of slv4;
begin
  aliased : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(at, k);
    y(0) <= k;
  end process;
  other : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure two(q : std_logic_vector; variable o : out std_logic_vector) is
    begin
      o := (o'range => '0');
      o(o'right) := q(q'left);
    end procedure;
  begin
    t := v;
    two(at, t); k := t(0);
    y(1) <= k;
  end process;
  other_first : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure both(variable a : inout std_logic_vector; q : std_logic_vector; variable o : out std_logic) is
    begin
      a(a'left) := '0';
      o := q(q'left);
    end procedure;
  begin
    t := v;
    both(t, at, k);
    y(2) <= k;
  end process;
  converted : process (all)
    variable u : unsigned(3 downto 0);
    variable k : std_logic;
    procedure mu(q : std_logic_vector; variable o : out std_logic) is
    begin
      u(3) := not u(3);
      o := q(q'left);
    end procedure;
  begin
    u := unsigned(v);
    mu(std_logic_vector(u), k);
    y(3) <= k;
  end process;
  qualified : process (all)
    variable t : slv4;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(slv4'(t), k);
    y(4) <= k;
  end process;
  parenthesised : process (all)
    variable t : slv4;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m((t), k);
    y(5) <= k;
  end process;
  alias_of_alias : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    alias bt : std_logic_vector(4 downto 1) is at;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(bt, k);
    y(6) <= k;
  end process;
  slice_of_alias : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(at(0 to 1), k);
    y(7) <= k;
  end process;
  alias_of_slice : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 1) is t(3 downto 2);
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(at, k);
    y(8) <= k;
  end process;
  element_of_alias : process (all)
    variable r : rows(0 to 1);
    alias ar : rows(1 to 2) is r;
    variable k : std_logic;
    procedure mr(q : std_logic_vector; variable o : out std_logic) is
    begin
      r(0)(3) := not r(0)(3);
      o := q(q'left);
    end procedure;
  begin
    r := (v, not v);
    mr(ar(1), k);
    y(9) <= k;
  end process;
  all_of_them : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(slv4'(std_logic_vector(unsigned'(unsigned(at)))), k);
    y(10) <= k;
  end process;
  of_a_parameter : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
    procedure outer(q : std_logic_vector; variable o : out std_logic) is
    begin
      m(q, o);
    end procedure;
  begin
    t := v;
    outer(at, k);
    y(11) <= k;
  end process;
  of_mode_in : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure mv(variable q : in std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    mv(at, k);
    y(12) <= k;
  end process;
  beside : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(at(1 to 3), k);
    y(13) <= k;
  end process;
  a_value : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure m(q : std_logic_vector; variable o : out std_logic) is
    begin
      t(3) := not t(3);
      o := q(q'left);
    end procedure;
  begin
    t := v;
    m(slv4'(not at), k);
    y(14) <= k;
  end process;
  target : process (all)
    variable t : slv4;
    alias at : std_logic_vector(0 to 3) is t;
    variable k : std_logic;
    procedure two(q : std_logic_vector; variable o : out std_logic_vector) is
    begin
      o := (o'range => '0');
      o(o'right) := q(q'left);
    end procedure;
  begin
    t := v;
    two(v, at); k := t(0);
    y(15) <= k;
  end process;
  parts : process (all)
    subtype pair is std_logic_vector(1 downto 0);
    variable t : slv4;
    procedure two(q : pair; variable o : out pair) is
    begin
      o := not q;
    end procedure;
  begin
    t := v;
    two(pair'(t(3 downto 2)), t(1 downto 0));
    y(16) <= t(0);
    two(pair(t(1 downto 0)), t(3 downto 2));
    y(17) <= t(3);
  end process;
  chosen : process (all)
    variable r : rows(0 to 2);
    variable i : integer;
    procedure two(q : slv4; variable o : out slv4) is
    begin
      o := not q;
    end procedure;
  begin
    i := 1;
    r := (v, v, v);
    two(r(i), r(i + 1));
    y(18) <= r(2)(0);
  end process;
end architecture;
