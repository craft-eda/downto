use work.line_code_pkg.all;

entity line_codec_tb is
  generic (CODE : code_t := MANCHESTER);
end entity line_codec_tb;

architecture sim of line_codec_tb is
  signal clk     : bit := '0';
  signal din     : bit := '0';
  signal chips   : bit_vector(1 downto 0);
  signal ready   : bit;
  signal running : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : configuration work.line_codec_cfg
    generic map (CODE => CODE, PREAMBLE => 4)
    port map (clk, din, chips, ready);

  process is
    constant PATTERN : bit_vector := b"1100_1010";
  begin
    wait until ready = '1';
    for i in PATTERN'range loop
      din <= PATTERN(i);
      wait until clk = '1';
      wait until clk = '1';
      case CODE is
        when MANCHESTER => assert chips(1) /= chips(0) report "missing mid-bit transition" severity failure;
        when NRZ        => assert chips = (PATTERN(i), PATTERN(i)) severity failure;
        when NRZI       => assert chips(1) = chips(0) severity failure;
      end case;
    end loop;
    running <= false;
    wait;
  end process;
end architecture sim;
