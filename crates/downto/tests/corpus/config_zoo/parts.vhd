library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity adder is
  generic (WIDTH : positive);
  port (
    a, b : in  unsigned(WIDTH - 1 downto 0);
    cin  : in  std_ulogic;
    sum  : out unsigned(WIDTH - 1 downto 0);
    cout : out std_ulogic
  );
end entity adder;

architecture ripple of adder is
begin
  chain : process (a, b, cin) is
    variable carry : std_ulogic;
  begin
    carry := cin;
    for i in 0 to WIDTH - 1 loop
      sum(i) <= a(i) xor b(i) xor carry;
      carry  := (a(i) and b(i)) or (carry and (a(i) xor b(i)));
    end loop;
    cout <= carry;
  end process chain;
end architecture ripple;

architecture lookahead of adder is
  signal full : unsigned(WIDTH downto 0);
begin
  full <= ('0' & a) + ('0' & b) + unsigned'(0 => cin);
  sum  <= full(WIDTH - 1 downto 0);
  cout <= full(WIDTH);
end architecture lookahead;

library ieee;
use ieee.std_logic_1164.all;

entity adder_rev is
  generic (N : positive);
  port (
    x, y      : in  std_ulogic_vector(N - 1 downto 0);
    carry_in  : in  std_ulogic;
    total     : out std_ulogic_vector(N - 1 downto 0);
    carry_out : out std_ulogic
  );
end entity adder_rev;

architecture gates of adder_rev is
  signal g, p : std_ulogic_vector(N - 1 downto 0);
  signal c    : std_ulogic_vector(N downto 0);
begin
  g <= x and y;
  p <= x xor y;
  c(0) <= carry_in;
  carries : for i in 0 to N - 1 generate
    c(i + 1) <= g(i) or (p(i) and c(i));
  end generate carries;
  total     <= p xor c(N - 1 downto 0);
  carry_out <= c(N);
end architecture gates;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pipe_reg is
  generic (
    WIDTH       : positive;
    RESET_VALUE : natural := 0
  );
  port (
    clk, rst : in  std_ulogic;
    d        : in  unsigned(WIDTH - 1 downto 0);
    q        : out unsigned(WIDTH - 1 downto 0)
  );
end entity pipe_reg;

architecture rtl of pipe_reg is
begin
  q <= to_unsigned(RESET_VALUE, WIDTH) when rst = '1' else d when rising_edge(clk);
end architecture rtl;

configuration pipe_reg_cfg of pipe_reg is
  for rtl
  end for;
end configuration pipe_reg_cfg;

library ieee;
use ieee.std_logic_1164.all;

entity parity_gen is
  port (
    data : in  std_ulogic_vector;
    p    : out std_ulogic
  );
end entity parity_gen;

architecture even of parity_gen is
begin
  p <= xor data;
end architecture even;

architecture odd of parity_gen is
begin
  p <= not (xor data);
end architecture odd;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity status_flags is
  port (
    value : in  unsigned;
    flags : out std_ulogic_vector(3 downto 0)
  );
end entity status_flags;

architecture rtl of status_flags is
  alias v : unsigned(value'length - 1 downto 0) is value;
begin
  flags(3)          <= nor v;
  flags(2)          <= v(v'high);
  flags(1 downto 0) <= std_ulogic_vector(v(1 downto 0));
end architecture rtl;
