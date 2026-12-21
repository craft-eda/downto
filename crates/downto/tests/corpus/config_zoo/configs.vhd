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

  -- Four stages add the salts 37 * i + 11, that is 48 + 85 + 122 + 159 =
  -- 414, so each output is the input of four cycles before plus 414,
  -- modulo 2 ** WIDTH, under either configuration.
  stimulus : process is
    constant LATENCY : positive := 4;
    constant SAMPLES : positive := 40;
    constant OFFSET  : natural := 414 mod 2 ** WIDTH;
    type value_list is array (0 to SAMPLES - 1) of natural;
    variable sent     : value_list;
    variable expected : unsigned(WIDTH - 1 downto 0);
    variable odd      : std_ulogic;
    variable failures : natural := 0;
  begin
    wait until rst = '0';
    for k in 0 to SAMPLES + LATENCY - 1 loop
      wait until falling_edge(clk);
      if k >= LATENCY then
        expected := to_unsigned((sent(k - LATENCY) + OFFSET) mod 2 ** WIDTH, WIDTH);
        odd := '0';
        for b in expected'range loop
          if expected(b) = '1' then
            odd := not odd;
          end if;
        end loop;
        if unsigned(dout_a) /= expected or unsigned(dout_b) /= expected
           or parity /= odd & odd then
          failures := failures + 1;
        end if;
        assert unsigned(dout_a) = expected and unsigned(dout_b) = expected
          report "sample " & integer'image(k - LATENCY) & ": small " & to_hstring(dout_a)
               & ", fast " & to_hstring(dout_b) & ", expected " & to_hstring(expected)
          severity error;
        assert parity = odd & odd
          report "parity " & to_string(parity) & " of " & to_hstring(expected) severity error;
      end if;
      if k < SAMPLES then
        sent(k) := (k * 29 + 200) mod 2 ** WIDTH;
        din <= std_ulogic_vector(to_unsigned(sent(k), WIDTH));
      end if;
    end loop;
    if failures = 0 then
      report "config_zoo: PASS";
    end if;
    std.env.finish;
  end process stimulus;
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
