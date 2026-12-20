library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity checksum is
  generic (
    WIDTH  : positive := 8;
    STAGES : positive := 4
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    din    : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dout   : out std_ulogic_vector(WIDTH - 1 downto 0);
    parity : out std_ulogic;
    zero   : out std_ulogic;
    sign   : out std_ulogic;
    low    : out std_ulogic_vector(1 downto 0);
    tally  : out natural
  );
end entity checksum;

architecture structural of checksum is
  component adder is
    generic (WIDTH : positive);
    port (
      a, b : in  unsigned(WIDTH - 1 downto 0);
      cin  : in  std_ulogic;
      sum  : out unsigned(WIDTH - 1 downto 0);
      cout : out std_ulogic
    );
  end component adder;

  component pipe_reg
    generic (
      WIDTH       : positive;
      RESET_VALUE : natural := 0
    );
    port (
      clk, rst : in  std_ulogic;
      d        : in  unsigned(WIDTH - 1 downto 0);
      q        : out unsigned(WIDTH - 1 downto 0)
    );
  end component;

  component parity_gen
    port (
      data : in  std_ulogic_vector;
      p    : out std_ulogic
    );
  end component;

  component status_flags
    port (
      value : in  unsigned;
      flags : out std_ulogic_vector(3 downto 0)
    );
  end component;

  component carry_counter
    generic (WIDTH : positive);
    port (
      clk, rst : in  std_ulogic;
      carry    : in  std_ulogic;
      count    : out unsigned(WIDTH - 1 downto 0)
    );
  end component;

  for par : parity_gen use entity work.parity_gen(even);

  subtype word_t is std_ulogic_vector(WIDTH - 1 downto 0);
  type stage_array is array (0 to STAGES) of unsigned(WIDTH - 1 downto 0);

  function salt(stage : positive) return unsigned is
  begin
    return to_unsigned((stage * 37 + 11) mod 2 ** WIDTH, WIDTH);
  end function salt;

  function count_of(v : unsigned) return natural is
  begin
    return to_integer(v);
  end function count_of;

  signal acc    : stage_array;
  signal carry  : std_ulogic_vector(1 to STAGES);
  signal any_cy : std_ulogic;
  signal result : word_t;
begin
  acc(0) <= unsigned(din);

  stage : for i in 1 to STAGES generate
    signal sum : unsigned(WIDTH - 1 downto 0);
  begin
    add : adder
      generic map (WIDTH => WIDTH)
      port map (a => acc(i - 1), b => salt(i), cin => '0', sum => sum, cout => carry(i));

    reg : pipe_reg
      generic map (WIDTH, RESET_VALUE => i)
      port map (clk, rst, d => sum, q => acc(i));
  end generate stage;

  any_cy <= or carry;

  par : parity_gen port map (data => result, p => parity);

  post : block is
  begin
    flagger : status_flags
      port map (
        value             => acc(STAGES),
        flags(3)          => zero,
        flags(2)          => sign,
        flags(1 downto 0) => low
      );

    counter : carry_counter
      generic map (WIDTH => 2 * WIDTH)
      port map (clk => clk, rst => rst, carry => any_cy, count_of(count) => tally);
  end block post;

  result <= word_t(acc(STAGES));
  dout   <= result;
end architecture structural;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity carry_counter is
  generic (WIDTH : positive);
  port (
    clk, rst : in  std_ulogic;
    carry    : in  std_ulogic;
    count    : out unsigned(WIDTH - 1 downto 0)
  );
end entity carry_counter;

architecture rtl of carry_counter is
  signal n : unsigned(WIDTH - 1 downto 0);
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        n <= (others => '0');
      elsif carry = '1' then
        n <= n + 1;
      end if;
    end if;
  end process;
  count <= n;
end architecture rtl;
