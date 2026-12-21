-- Generic and port maps of entities, components and blocks: generic types
-- whose actuals give the types of later formals, a box default, individual
-- association of a record and an array, conversions in the formal and the
-- actual part, open, positional actuals and defaults (LRM 6.5.6, 6.5.7).
-- NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sub(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
  function to_bit (x : boolean) return bit;
  function to_boolean (x : bit) return boolean;
end package;
package body p is
  function to_bit (x : boolean) return bit is
  begin
    return '0';
  end function;
  function to_boolean (x : bit) return boolean is
  begin
    return false;
  end function;
end package body;

use work.p.all;
entity sub is
  generic (
    n : integer;
    type t;
    function same (x, y : t) return boolean is <>;
    function pick (x : t) return t;
    m : natural := 1
  );
  port (
    i : in t;
    o : out t;
    r : in pair;
    v : out bit_vector(0 to 1);
    c : out bit;
    d : in boolean := false
  );
end;
architecture a of sub is
begin
end;

use work.p.all;
entity e is
end;
architecture a of e is
  function same (x, y : integer) return boolean is
  begin
    return x = y;
  end function;
  function id (x : integer) return integer is
  begin
    return x;
  end function;
  signal x, y : integer;
  signal s, q : bit;
  signal w : bit_vector(0 to 3);
  signal flag : boolean;
  component comp is
    generic (k : positive := 2);
    port (a : in bit_vector(0 to 1); z : out bit);
  end component;
begin
  -- Generic types, a box default and a subprogram actual; the ports
  -- of the generic type take the actual type. Individual association of
  -- a record and an array, and a conversion in the formal part and one
  -- in the actual part.
  u1 : entity work.sub
    generic map (n => 1, t => integer, pick => id)
    port map (i => x + 1, o => y, r.a => s, r.b => '1', v(0) => w(0), v(1) => w(1),
              to_boolean(c) => flag, d => to_boolean(s));
  -- Positional association and open.
  u2 : entity work.sub
    generic map (n => 2, t => integer, same => same, pick => id, m => open)
    port map (x, open, (s, q), open, open);
  -- A component with a defaulted generic; a block with its own maps.
  u3 : comp port map (a => w(0 to 1), z => q);
  u4 : component comp generic map (k => 3) port map (w(2 to 3), open);
  b1 : block is
    generic (g : integer := 0);
    generic map (g => 4);
    port (pi : in bit; po : out bit);
    port map (pi => s, po => open);
  begin
  end block;
  g1 : for k in 0 to 1 generate
    u : comp port map (a => w(2 * k to 2 * k + 1), z => w(k));
  end generate;
end;
