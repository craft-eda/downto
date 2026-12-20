-- An adder and a multiplier, each with two interchangeable architectures.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity adder is
  generic (WIDTH : positive := 8);
  port (
    x, y : in  unsigned(WIDTH - 1 downto 0);
    cin  : in  std_ulogic := '0';
    sum  : out unsigned(WIDTH - 1 downto 0);
    cout : out std_ulogic);
end entity adder;

-- Bit-serial carry chain.
architecture ripple of adder is
begin
  chain : process (x, y, cin) is
    variable c : std_ulogic;
  begin
    c := cin;
    for i in 0 to WIDTH - 1 loop
      sum(i) <= x(i) xor y(i) xor c;
      c      := (x(i) and y(i)) or (c and (x(i) xor y(i)));
    end loop;
    cout <= c;
  end process chain;
end architecture ripple;

-- Parallel prefix (Kogge-Stone) carry computation.
architecture lookahead of adder is
  function ceil_log2 (n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function ceil_log2;

  constant LEVELS : natural := ceil_log2(WIDTH);

  type level_t is array (natural range <>) of std_ulogic_vector(WIDTH - 1 downto 0);

  signal g, p  : level_t(0 to LEVELS);
  signal carry : std_ulogic_vector(WIDTH downto 0);
begin
  g(0) <= std_ulogic_vector(x and y);
  p(0) <= std_ulogic_vector(x xor y);

  stages : for l in 1 to LEVELS generate
    constant SPAN : positive := 2 ** (l - 1);
  begin
    bits : for i in 0 to WIDTH - 1 generate
      combine : if i >= SPAN generate
        g(l)(i) <= g(l - 1)(i) or (p(l - 1)(i) and g(l - 1)(i - SPAN));
        p(l)(i) <= p(l - 1)(i) and p(l - 1)(i - SPAN);
      else generate
        g(l)(i) <= g(l - 1)(i);
        p(l)(i) <= p(l - 1)(i);
      end generate combine;
    end generate bits;
  end generate stages;

  carry(0) <= cin;
  carries : for i in 0 to WIDTH - 1 generate
    carry(i + 1) <= g(LEVELS)(i) or (p(LEVELS)(i) and cin);
  end generate carries;

  sum  <= unsigned(p(0) xor carry(WIDTH - 1 downto 0));
  cout <= carry(WIDTH);
end architecture lookahead;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity multiplier is
  generic (WIDTH : positive := 8);
  port (
    a, b : in  unsigned(WIDTH - 1 downto 0);
    p    : out unsigned(2 * WIDTH - 1 downto 0));
end entity multiplier;

architecture shift_add of multiplier is
begin
  compute : process (a, b) is
    variable acc : unsigned(2 * WIDTH - 1 downto 0);
  begin
    acc := (others => '0');
    for i in b'reverse_range loop
      if b(i) = '1' then
        acc := acc + shift_left(resize(a, acc'length), i);
      end if;
    end loop;
    p <= acc;
  end process compute;
end architecture shift_add;

architecture builtin of multiplier is
begin
  p <= a * b;
end architecture builtin;
