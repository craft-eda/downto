configuration checksum_small of checksum is
  for structural
    for stage
      for add : adder
        use entity work.adder(ripple);
      end for;
      for all : pipe_reg
        use configuration work.pipe_reg_cfg;
      end for;
    end for;
    for post
      for flagger : status_flags
        use entity work.status_flags(rtl);
      end for;
      for others : carry_counter
        use entity work.carry_counter(rtl)
          generic map (WIDTH => WIDTH);
      end for;
    end for;
  end for;
end configuration checksum_small;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

configuration checksum_fast of checksum is
  for structural
    for stage(1)
      for add : adder
        use entity work.adder(lookahead);
      end for;
    end for;
    for stage(2 to 3)
      for add : adder
        use entity work.adder_rev(gates)
          generic map (N => WIDTH)
          port map (
            x                => std_ulogic_vector(a),
            y                => std_ulogic_vector(b),
            carry_in         => cin,
            unsigned(total)  => sum,
            carry_out        => cout
          );
      end for;
      for reg : pipe_reg
        use entity work.pipe_reg(rtl)
          generic map (WIDTH => WIDTH, RESET_VALUE => RESET_VALUE);
      end for;
    end for;
    for stage(4)
      for add : adder
        use entity work.adder(ripple);
      end for;
    end for;
  end for;
end configuration checksum_fast;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity checksum_tb is
  generic (WIDTH : positive := 8);
end entity checksum_tb;

architecture bench of checksum_tb is
  component checksum is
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
  end component;

  signal clk, rst  : std_ulogic := '1';
  signal din       : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal dout_a    : std_ulogic_vector(WIDTH - 1 downto 0);
  signal dout_b    : std_ulogic_vector(WIDTH - 1 downto 0);
  signal parity    : std_ulogic_vector(0 to 1);
  signal tally     : natural;
begin
  clk <= not clk after 5 ns;
  rst <= '0' after 12 ns;
  din <= std_ulogic_vector(unsigned(din) + 1) after 10 ns;

  small : checksum
    generic map (WIDTH => WIDTH, STAGES => 4)
    port map (clk, rst, din, dout_a, parity(0), open, open, open, open);

  fast : checksum
    generic map (WIDTH => WIDTH)
    port map (
      clk    => clk,
      rst    => rst,
      din    => din,
      dout   => dout_b,
      parity => parity(1),
      tally  => tally,
      zero   => open,
      sign   => open,
      low    => open
    );

  check : process (clk) is
  begin
    if falling_edge(clk) and rst = '0' then
      assert dout_a = dout_b report "configurations disagree" severity error;
    end if;
  end process check;
end architecture bench;

configuration checksum_tb_cfg of checksum_tb is
  for bench
    for small : checksum
      use configuration work.checksum_small;
    end for;
    for fast : checksum
      use configuration work.checksum_fast;
    end for;
  end for;
end configuration checksum_tb_cfg;
