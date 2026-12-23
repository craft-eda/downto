-- By default, a subtype whose array or record constraint is imposed on a
-- type mark that is already constrained is as static as its constraints
-- and its mark, as common practice reads LRM 9.4.2 and 9.4.3, so nothing
-- but the globally static choice dg is reported; --strict reports DT0913
-- at the other places.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.n : std.standard.integer
-- CHECK-NEXT: t.vhd:1790..1805: error[DT0386]: this choice is only globally static, as the subtype of dg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : natural := 3);
end;
architecture a of e is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type rr is record f : bit_vector; h : u2; end record;
  type ar is array (natural range <>) of rr;
  type mem is array (natural range <>) of bit_vector(7 downto 0);
  subtype c is u2(0 to 1);
  subtype d is c(open)(3 downto 0);
  subtype cg is u2(0 to g);
  subtype dg is cg(open)(3 downto 0);
  subtype d3 is u3(0 to 0)(0 to 1);
  subtype f3 is d3(open)(open)(3 downto 0);
  subtype ra is ar(0 to 1);
  subtype rc7 is ra(open)(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype r1 is rr(f(3 downto 0));
  subtype r3 is r1(h(0 to 1)(7 downto 0));
  subtype a1 is ar(0 to 1)(f(3 downto 0));
  subtype a3 is a1(open)(h(0 to 1)(7 downto 0));
  type ar3 is array (natural range <>) of r3;
  subtype x3 is ar3(0 to 2);
  subtype m4 is mem(0 to 3);
  type lc is record t : bit_vector(0 to 3); u : bit_vector; end record;
  subtype lc2 is lc(u(0 to 1));
  type la2 is array (0 to 1) of lc2;
  signal s : d;
  constant kd : d := (others => "0000");
  constant kk : rc7 := (others => (f => "0000", h => (0 => x"00", 1 => x"01")));
  alias xd is <<signal .e.s : d>>;
  alias xk is <<constant .e.kk : ra(open)(f(3 downto 0), h(0 to 1)(7 downto 0))>>;
begin
  g1 : if kd(0) = "0000" generate
  end generate;
  process
    variable n : integer := 0;
  begin
    case n is
      when d'length => null;
      when s'length + 10 => null;
      when xd'length + 20 => null;
      when f3'length + 30 => null;
      when f3'element'length + 40 => null;
      when rc7'length + 50 => null;
      when a3'length + 60 => null;
      when x3'length + 70 => null;
      when m4'length + 80 => null;
      when xk'length + 90 => null;
      when dg'length + 100 => null;
      when m4'length + boolean'pos(bit_vector'("01") = "01") + 110 => null;
      when la2'length + 120 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
