-- Literals, constants with locally static values, generics, attributes of
-- locally static subtypes and predefined operators on them meet the same
-- requirements, a generic where a globally static expression is enough
-- (LRM 9.4.2, 9.4.3).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : integer := 3; fast : boolean := true);
  port (p : in integer; clk : in bit);
end;
architecture a of e is
  constant k : integer := 2;
  constant half : integer := g / 2;
  type small is range 0 to k * 4;
  type real_range is range 0.0 to 2.5;
  type dist is range 0 to integer'high
    units
      um;
      mm = 1000 um;
    end units;
  subtype wide is integer range 0 to g;
  signal s : integer;
  function first_of (v : integer_vector) return integer is
  begin
    return v(v'low);
  end;
  subtype rint is first_of integer;
  signal gs : rint register;
  disconnect gs : rint after g * 1 ns;
  type colour is (red, green, blue);
begin
  rows : for i in 0 to half generate
  end generate;
  cols : for c in colour generate
  end generate;
  maybe : if fast and g > 1 generate
  end generate;
  pick : case g generate
    when k =>
    when half + 1 =>
    when others =>
  end generate;
  with p select
    s <= 1 when k,
         2 when others;
  process
    variable v : integer;
    variable col : colour;
  begin
    case v is
      when k => null;
      when k + 1 | 10 to 20 => null;
      when natural'high => null;
      when others => null;
    end case;
    case col is
      when red => null;
      when colour'succ(red) => null;
      when others => null;
    end case;
    with v select
      v := 1 when k,
           2 when others;
    wait;
  end process;
end;
