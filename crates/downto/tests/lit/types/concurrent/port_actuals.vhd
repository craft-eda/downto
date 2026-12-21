-- Actuals that the port rules allow (LRM 6.5.6.3, 6.5.7.3): expressions
-- for ports of mode in, open, a buffer port for a formal of mode out, a
-- port of any mode for a formal of mode linkage, also of a block, and
-- static names built from a generate parameter. Associating a port of mode
-- linkage with a formal of mode linkage does not read it (LRM 6.5.2). NVC
-- 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  generic (g : integer := 0);
  port (i : in bit; o : out bit; b : buffer bit; io : inout bit; l : linkage bit;
        w : out bit_vector(0 to 1); d : in bit := '1');
end;
architecture a of sub is
begin
end;

entity top is
  port (pi : in bit; po : out bit; pb : buffer bit; pio : inout bit; pl : linkage bit);
end;
architecture a of top is
  constant c : bit := '0';
  signal s, t : bit;
  signal v : bit_vector(0 to 3);
  function f (x : bit) return bit is
  begin
    return x;
  end function;
begin
  -- Expressions, constants and function calls for ports of mode in.
  u1 : entity work.sub port map (i => c, o => s, b => t, io => v(2), l => v(3), w => v(0 to 1));
  u2 : entity work.sub port map (i => f(s) and t, o => open, b => open, io => open, l => open, w => open);
  -- Ports of the enclosing entity: buffer for out, any mode for linkage.
  u3 : entity work.sub port map (i => pi, o => pb, b => pb, io => pio, l => pi, w => open);
  u4 : entity work.sub port map (i => pio, o => po, b => open, io => open, l => pl, w => open);
  -- A static name of a generate parameter's element.
  -- A block port of mode linkage takes a port of mode linkage.
  b1 : block is
    port (bl : linkage bit; bi : in bit);
    port map (bl => pl, bi => pio);
  begin
  end block;
  g1 : for k in 0 to 1 generate
    u : entity work.sub port map (i => v(k), o => v(k + 2), b => open, io => open, l => open, w => open);
  end generate;
end;
