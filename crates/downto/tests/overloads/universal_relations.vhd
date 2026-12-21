-- Relations and logical operators over universal expressions, in
-- declarations, conditions and generate schemes, with and without an
-- explicit INTEGER "+" imported.

-- CASE: r00 d1 =
-- TOOLS: accept
-- ROW: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e00 is end;
architecture t of e00 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 = 3;
begin
end;

-- CASE: r01 d2 =
-- TOOLS: accept
-- ROW: 2 * 3 = 1 + 4 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e01 is end;
architecture t of e01 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 = 1 + 4;
begin
end;

-- CASE: r02 d3 =
-- TOOLS: accept
-- ROW: (1 + 2) * 3 = 2 ** 3 - 1 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e02 is end;
architecture t of e02 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 = 2 ** 3 - 1;
begin
end;

-- CASE: r03 d1 /=
-- TOOLS: accept
-- ROW: 1 + 2 /= 3 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e03 is end;
architecture t of e03 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 /= 3;
begin
end;

-- CASE: r04 d2 /=
-- TOOLS: accept
-- ROW: 2 * 3 /= 1 + 4 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e04 is end;
architecture t of e04 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 /= 1 + 4;
begin
end;

-- CASE: r05 d3 /=
-- TOOLS: accept
-- ROW: (1 + 2) * 3 /= 2 ** 3 - 1 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e05 is end;
architecture t of e05 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 /= 2 ** 3 - 1;
begin
end;

-- CASE: r06 d1 <
-- TOOLS: accept
-- ROW: 1 + 2 < 3 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e06 is end;
architecture t of e06 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 < 3;
begin
end;

-- CASE: r07 d2 <
-- TOOLS: accept
-- ROW: 2 * 3 < 1 + 4 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e07 is end;
architecture t of e07 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 < 1 + 4;
begin
end;

-- CASE: r08 d3 <
-- TOOLS: accept
-- ROW: (1 + 2) * 3 < 2 ** 3 - 1 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e08 is end;
architecture t of e08 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 < 2 ** 3 - 1;
begin
end;

-- CASE: r09 d1 <=
-- TOOLS: accept
-- ROW: 1 + 2 <= 3 => std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e09 is end;
architecture t of e09 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 <= 3;
begin
end;

-- CASE: r10 d2 <=
-- TOOLS: accept
-- ROW: 2 * 3 <= 1 + 4 => std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e10 is end;
architecture t of e10 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 <= 1 + 4;
begin
end;

-- CASE: r11 d3 <=
-- TOOLS: accept
-- ROW: (1 + 2) * 3 <= 2 ** 3 - 1 => std.standard.boolean via implicit "<=" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e11 is end;
architecture t of e11 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 <= 2 ** 3 - 1;
begin
end;

-- CASE: r12 d1 >
-- TOOLS: accept
-- ROW: 1 + 2 > 3 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e12 is end;
architecture t of e12 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 > 3;
begin
end;

-- CASE: r13 d2 >
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e13 is end;
architecture t of e13 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 > 1 + 4;
begin
end;

-- CASE: r14 d3 >
-- TOOLS: accept
-- ROW: (1 + 2) * 3 > 2 ** 3 - 1 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e14 is end;
architecture t of e14 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 > 2 ** 3 - 1;
begin
end;

-- CASE: r15 d1 >=
-- TOOLS: accept
-- ROW: 1 + 2 >= 3 => std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e15 is end;
architecture t of e15 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 >= 3;
begin
end;

-- CASE: r16 d2 >=
-- TOOLS: accept
-- ROW: 2 * 3 >= 1 + 4 => std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e16 is end;
architecture t of e16 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 >= 1 + 4;
begin
end;

-- CASE: r17 d3 >=
-- TOOLS: accept
-- ROW: (1 + 2) * 3 >= 2 ** 3 - 1 => std.standard.boolean via implicit ">=" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: (1 + 2) => universal_integer
-- ROW: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 2 ** 3 - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 ** 3 => universal_integer via implicit "**" [universal_integer, std.standard.integer] of universal_integer
-- ROW: 2 @2 => universal_integer
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => universal_integer
entity e17 is end;
architecture t of e17 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1 + 2) * 3 >= 2 ** 3 - 1;
begin
end;

-- CASE: r18 if cond
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e18 is end;
architecture t of e18 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
begin
  process begin
    if 2 * 3 > 1 + 4 then null; end if;
    wait;
  end process;
end;

-- CASE: r19 assert cond
-- TOOLS: accept
-- ROW: s'length - 1 > 0 + 0 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length - 1 => universal_integer via implicit "-" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length => universal_integer attribute length
-- ROW: s => std.standard.bit_vector
-- ROW: 1 => universal_integer
-- ROW: 0 + 0 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 0 @3 => universal_integer
-- ROW: 0 @4 => universal_integer
entity e19 is end;
architecture t of e19 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
begin
  process begin
    assert s'length - 1 > 0 + 0;
    wait;
  end process;
end;

-- CASE: r20 when cond
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e20 is end;
architecture t of e20 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  signal y : bit;
begin
  y <= '1' when 2 * 3 > 1 + 4 else '0';
end;

-- CASE: r21 while cond
-- TOOLS: accept
-- ROW: 2 * 3 < 1 + 4 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e21 is end;
architecture t of e21 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
begin
  process begin
    while 2 * 3 < 1 + 4 loop exit; end loop;
    wait;
  end process;
end;

-- CASE: r22 generate cond
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e22 is end;
architecture t of e22 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
begin
  g : if 2 * 3 > 1 + 4 generate end generate;
end;

-- CASE: r23 and
-- TOOLS: accept
-- ROW: (2 * 3 > 1 + 4) and (1 + 1 = 2) => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: (2 * 3 > 1 + 4) => std.standard.boolean
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 4 => universal_integer
-- ROW: (1 + 1 = 2) => std.standard.boolean
-- ROW: 1 + 1 = 2 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @2 => universal_integer
-- ROW: 1 @3 => universal_integer
-- ROW: 2 @2 => universal_integer
entity e23 is end;
architecture t of e23 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (2 * 3 > 1 + 4) and (1 + 1 = 2);
begin
end;

-- CASE: r24 or
-- TOOLS: accept
-- ROW: 2 * 3 > 1 + 4 or 1 + 1 /= 2 => std.standard.boolean via implicit "or" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 @1 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @1 => universal_integer
-- ROW: 4 => universal_integer
-- ROW: 1 + 1 /= 2 => std.standard.boolean via implicit "/=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 @2 => universal_integer
-- ROW: 1 @3 => universal_integer
-- ROW: 2 @2 => universal_integer
entity e24 is end;
architecture t of e24 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 > 1 + 4 or 1 + 1 /= 2;
begin
end;

-- CASE: r25 not
-- TOOLS: accept
-- ROW: not (2 * 3 > 1 + 4) => std.standard.boolean via implicit "not" [std.standard.boolean] of std.standard.boolean
-- ROW: (2 * 3 > 1 + 4) => std.standard.boolean
-- ROW: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
-- ROW: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 => universal_integer
-- ROW: 4 => universal_integer
entity e25 is end;
architecture t of e25 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := not (2 * 3 > 1 + 4);
begin
end;

-- CASE: r26 attr = attr expr
-- TOOLS: accept
-- ROW: s'length * 2 = s'length + 8 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length * 2 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @1 => universal_integer attribute length
-- ROW: s @1 => std.standard.bit_vector
-- ROW: 2 => universal_integer
-- ROW: s'length + 8 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: s'length @2 => universal_integer attribute length
-- ROW: s @2 => std.standard.bit_vector
-- ROW: 8 => universal_integer
entity e26 is end;
architecture t of e26 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := s'length * 2 = s'length + 8;
begin
end;

-- CASE: r27 attr high-low
-- TOOLS: accept
-- ROW: s'high - s'low + 1 = s'length => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'high - s'low + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'high - s'low => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s'high => std.standard.integer attribute high
-- ROW: s @1 => std.standard.bit_vector
-- ROW: s'low => std.standard.integer attribute low
-- ROW: s @2 => std.standard.bit_vector
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: s'length => std.standard.integer (from universal_integer) attribute length
-- ROW: s @3 => std.standard.bit_vector
entity e27 is end;
architecture t of e27 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := s'high - s'low + 1 = s'length;
begin
end;

-- CASE: r28 phys quotient > expr
-- TOOLS: accept
-- ROW: 10 ns / 1 ps > 2 * 3 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 10 ns / 1 ps => universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 10 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e28 is end;
architecture t of e28 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 10 ns / 1 ps > 2 * 3;
begin
end;

-- CASE: r29 phys quotient = lit
-- TOOLS: accept
-- ROW: 1 ns / 1 ps = 1000 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 ns / 1 ps => universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 1 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
-- ROW: 1000 => universal_integer
entity e29 is end;
architecture t of e29 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 ns / 1 ps = 1000;
begin
end;

-- CASE: r30 phys quotient sum
-- TOOLS: accept
-- ROW: 1 ns / 1 ps + 1 > 2 * 3 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 ns / 1 ps + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 ns / 1 ps => universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 1 ns => std.standard.time
-- ROW: 1 ps => std.standard.time
-- ROW: 1 => universal_integer
-- ROW: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 => universal_integer
-- ROW: 3 @3 => universal_integer
entity e30 is end;
architecture t of e30 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 ns / 1 ps + 1 > 2 * 3;
begin
end;

-- CASE: r31 object = expr
-- TOOLS: accept
-- ROW: n = 1 + 2 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: n => std.standard.integer
-- ROW: 1 + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
entity e31 is end;
architecture t of e31 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := n = 1 + 2;
begin
end;

-- CASE: r32 expr = object
-- TOOLS: accept
-- ROW: 2 * 3 = n => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 * 3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: n => std.standard.integer
entity e32 is end;
architecture t of e32 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 = n;
begin
end;

-- CASE: r33 my_int object = expr
-- TOOLS: accept
-- ROW: m = 1 + 2 => std.standard.boolean via implicit "=" [work.e33(t).my_int, work.e33(t).my_int] of work.e33(t).my_int
-- ROW: m => work.e33(t).my_int
-- ROW: 1 + 2 => work.e33(t).my_int via implicit "+" [work.e33(t).my_int, work.e33(t).my_int] of work.e33(t).my_int
-- ROW: 1 => work.e33(t).my_int (from universal_integer)
-- ROW: 2 => work.e33(t).my_int (from universal_integer)
entity e33 is end;
architecture t of e33 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := m = 1 + 2;
begin
end;

-- CASE: r34 my_int object * lit > expr
-- TOOLS: accept
-- ROW: m * 2 > 1 + 4 => std.standard.boolean via implicit ">" [work.e34(t).my_int, work.e34(t).my_int] of work.e34(t).my_int
-- ROW: m * 2 => work.e34(t).my_int via implicit "*" [work.e34(t).my_int, work.e34(t).my_int] of work.e34(t).my_int
-- ROW: m => work.e34(t).my_int
-- ROW: 2 => work.e34(t).my_int (from universal_integer)
-- ROW: 1 + 4 => work.e34(t).my_int via implicit "+" [work.e34(t).my_int, work.e34(t).my_int] of work.e34(t).my_int
-- ROW: 1 => work.e34(t).my_int (from universal_integer)
-- ROW: 4 => work.e34(t).my_int (from universal_integer)
entity e34 is end;
architecture t of e34 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := m * 2 > 1 + 4;
begin
end;

-- CASE: r35 real d1
-- TOOLS: accept
-- ROW: 1.5 + 2.0 > 3.0 => std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- ROW: 1.5 + 2.0 => universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- ROW: 1.5 => universal_real
-- ROW: 2.0 => universal_real
-- ROW: 3.0 @3 => universal_real
entity e35 is end;
architecture t of e35 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1.5 + 2.0 > 3.0;
begin
end;

-- CASE: r36 real d2
-- TOOLS: accept
-- ROW: 1.5 * 2.0 > 1.0 + 2.0 => std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- ROW: 1.5 * 2.0 => universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- ROW: 1.5 => universal_real
-- ROW: 2.0 @1 => universal_real
-- ROW: 1.0 + 2.0 => universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- ROW: 1.0 => universal_real
-- ROW: 2.0 @2 => universal_real
entity e36 is end;
architecture t of e36 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1.5 * 2.0 > 1.0 + 2.0;
begin
end;

-- CASE: r37 real d3
-- TOOLS: accept
-- ROW: (1.0 + 2.0) * 3.0 /= 2.0 ** 2 - 1.0 => std.standard.boolean via implicit "/=" [universal_real, universal_real] of universal_real
-- ROW: (1.0 + 2.0) * 3.0 => universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- ROW: (1.0 + 2.0) => universal_real
-- ROW: 1.0 + 2.0 => universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- ROW: 1.0 @1 => universal_real
-- ROW: 2.0 @1 => universal_real
-- ROW: 3.0 @3 => universal_real
-- ROW: 2.0 ** 2 - 1.0 => universal_real via implicit "-" [universal_real, universal_real] of universal_real
-- ROW: 2.0 ** 2 => universal_real via implicit "**" [universal_real, std.standard.integer] of universal_real
-- ROW: 2.0 @2 => universal_real
-- ROW: 2 => std.standard.integer (from universal_integer)
-- ROW: 1.0 @2 => universal_real
entity e37 is end;
architecture t of e37 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := (1.0 + 2.0) * 3.0 /= 2.0 ** 2 - 1.0;
begin
end;

-- CASE: r38 real / real < expr
-- TOOLS: accept
-- ROW: 1.0 / 2.0 < 0.75 * 1.0 => std.standard.boolean via implicit "<" [universal_real, universal_real] of universal_real
-- ROW: 1.0 / 2.0 => universal_real via implicit "/" [universal_real, universal_real] of universal_real
-- ROW: 1.0 @1 => universal_real
-- ROW: 2.0 => universal_real
-- ROW: 0.75 * 1.0 => universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- ROW: 0.75 => universal_real
-- ROW: 1.0 @2 => universal_real
entity e38 is end;
architecture t of e38 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1.0 / 2.0 < 0.75 * 1.0;
begin
end;

-- CASE: r39 mixed ureal*uint > ureal
-- TOOLS: accept
-- ROW: 1.5 * 2 > 1.0 => std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- ROW: 1.5 * 2 => universal_real via implicit "*" [universal_real, universal_integer] of universal_real
-- ROW: 1.5 => universal_real
-- ROW: 2 => universal_integer
-- ROW: 1.0 => universal_real
entity e39 is end;
architecture t of e39 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1.5 * 2 > 1.0;
begin
end;

-- CASE: r40 real object = expr
-- TOOLS: accept
-- ROW: r = 1.0 + 2.0 => std.standard.boolean via implicit "=" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: r => std.standard.real
-- ROW: 1.0 + 2.0 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 => std.standard.real (from universal_real)
-- ROW: 2.0 => std.standard.real (from universal_real)
entity e40 is end;
architecture t of e40 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := r = 1.0 + 2.0;
begin
end;

-- CASE: r41 my_real object < expr
-- TOOLS: accept
-- ROW: mr < 1.0 * 2.0 => std.standard.boolean via implicit "<" [work.e41(t).my_real, work.e41(t).my_real] of work.e41(t).my_real
-- ROW: mr => work.e41(t).my_real
-- ROW: 1.0 * 2.0 => work.e41(t).my_real via implicit "*" [work.e41(t).my_real, work.e41(t).my_real] of work.e41(t).my_real
-- ROW: 1.0 => work.e41(t).my_real (from universal_real)
-- ROW: 2.0 => work.e41(t).my_real (from universal_real)
entity e41 is end;
architecture t of e41 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := mr < 1.0 * 2.0;
begin
end;

-- CASE: r42 pk d1 =
-- TOOLS: accept
-- RUN: e42 nvc=b=false ghdl=b=true
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 => universal_integer
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 3 @3 => universal_integer
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e42 is end;
architecture t of e42 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 1 + 2 = 3;
begin
  process begin report "b=" & boolean'image(b); wait; end process;
end;

-- CASE: r43 pk d2 >
-- TOOLS: accept
-- RUN: e43 nvc=b=false ghdl=b=true
-- UNDECIDED: 2 * 3 > 1 + 4 => std.standard.boolean via implicit ">" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 3 @3 => universal_integer
-- UNDECIDED: 1 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 => universal_integer
-- UNDECIDED: 4 => universal_integer
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e43 is end;
architecture t of e43 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := 2 * 3 > 1 + 4;
begin
  process begin report "b=" & boolean'image(b); wait; end process;
end;

-- CASE: r44 pk object = expr
-- TOOLS: accept
-- RUN: e44 b=false
-- ROW: n = 1 + 2 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: n => std.standard.integer
-- ROW: 1 + 2 => std.standard.integer via work.pk."+"
-- ROW: 1 => std.standard.integer (from universal_integer)
-- ROW: 2 => std.standard.integer (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e44 is end;
architecture t of e44 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := n = 1 + 2;
begin
  process begin report "b=" & boolean'image(b); wait; end process;
end;

-- CASE: r45 pk attr
-- TOOLS: accept
-- RUN: e45 nvc=b=false ghdl=b=true
-- UNDECIDED: s'length + 1 < 2 * 3 + 4 => std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: s'length + 1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: s'length => universal_integer attribute length
-- UNDECIDED: s => std.standard.bit_vector
-- UNDECIDED: 1 => universal_integer
-- UNDECIDED: 2 * 3 + 4 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 * 3 => universal_integer via implicit "*" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 3 @3 => universal_integer
-- UNDECIDED: 4 => universal_integer
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e45 is end;
architecture t of e45 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := s'length + 1 < 2 * 3 + 4;
begin
  process begin report "b=" & boolean'image(b); wait; end process;
end;

-- CASE: r46 pk if
-- TOOLS: accept
-- RUN: e46 nvc=b=false ghdl=b=true
-- UNDECIDED: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 + 2 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- UNDECIDED: 1 => universal_integer
-- UNDECIDED: 2 => universal_integer
-- UNDECIDED: 3 @3 => universal_integer
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e46 is end;
architecture t of e46 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
begin
  process begin
    if 1 + 2 = 3 then report "b=true"; else report "b=false"; end if;
    wait;
  end process;
end;

-- CASE: r47 pk my_int object
-- TOOLS: accept
-- RUN: e47 b=true
-- ROW: m = 1 + 2 => std.standard.boolean via implicit "=" [work.e47(t).my_int, work.e47(t).my_int] of work.e47(t).my_int
-- ROW: m => work.e47(t).my_int
-- ROW: 1 + 2 => work.e47(t).my_int via implicit "+" [work.e47(t).my_int, work.e47(t).my_int] of work.e47(t).my_int
-- ROW: 1 => work.e47(t).my_int (from universal_integer)
-- ROW: 2 => work.e47(t).my_int (from universal_integer)
package pk is
  function "+" (l, r : integer) return integer;
end package;
package body pk is
  function "+" (l, r : integer) return integer is begin return 42; end function;
end package body;
use work.pk.all;
entity e47 is end;
architecture t of e47 is
  type my_int is range 0 to 100;
  type my_real is range 0.0 to 100.0;
  signal s : bit_vector(7 downto 0);
  constant n : integer := 3;
  constant m : my_int := 3;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant b : boolean := m = 1 + 2;
begin
  process begin report "b=" & boolean'image(b); wait; end process;
end;
