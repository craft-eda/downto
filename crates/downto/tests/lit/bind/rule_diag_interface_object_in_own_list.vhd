-- A name that denotes a port or a parameter does not stand in the interface list
-- that declares it: not in a subtype or a default of an entity, a component, a
-- block or a subprogram, nor of a subprogram that is a generic. A generic list
-- may read its earlier generics (LRM 6.5.6.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:112..113: error[DT0225]: parameter x is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:187..188: error[DT0225]: port a is named in a declaration of its own port list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:311..312: error[DT0225]: port m is named in a declaration of its own port list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:381..382: error[DT0225]: parameter u is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:442..443: error[DT0225]: parameter u is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:607..608: error[DT0225]: port s is named in a declaration of its own port list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : integer := 4; h : integer := g;
           procedure gp (x : integer; y : bit_vector(x to 3)) is <>);
  port (a : in bit_vector(g downto 0); b : out bit_vector(a'length - 1 downto 0));
end entity;
architecture r of e is
  component c is
    port (m : in bit_vector; n : in bit_vector(m'range));
  end component;
  function f (u : integer; v : integer := u) return integer;
  function f (u : integer; v : integer := u) return integer is
  begin
    return u;
  end;
  signal u : bit_vector(3 downto 0);
begin
  bl : block
    port (s : in bit_vector(3 downto 0); t : in bit_vector(s'range));
    port map (u, u);
  begin
  end block;
end;
