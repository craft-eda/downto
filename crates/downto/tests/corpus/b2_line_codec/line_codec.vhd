package line_code_pkg is
  type code_t is (NRZ, NRZI, MANCHESTER);
end package line_code_pkg;

-- One line symbol per data bit, two half-bit chips per symbol.
entity bit_encoder is
  port (
    clk   : in  bit;
    din   : in  bit;
    chips : out bit_vector(1 downto 0)
  );
end entity bit_encoder;

architecture nrz of bit_encoder is
begin
  chips <= din & din when clk'event and clk = '1';
end architecture nrz;

architecture nrzi of bit_encoder is
  signal level : bit := '0';
begin
  process (clk) is
    variable next_level : bit;
  begin
    if clk'event and clk = '1' then
      next_level := level xor din;
      level <= next_level;
      chips <= next_level & next_level;
    end if;
  end process;
end architecture nrzi;

architecture manchester of bit_encoder is
begin
  chips <= din & not din when clk'event and clk = '1';
end architecture manchester;

use work.line_code_pkg.all;

entity line_codec is
  generic (
    CODE     : code_t   := MANCHESTER;
    PREAMBLE : natural  := 8
  );
  port (
    clk   : in  bit;
    din   : in  bit;
    chips : out bit_vector(1 downto 0);
    ready : out bit
  );
end entity line_codec;

architecture rtl of line_codec is
  component bit_encoder is
    port (
      clk   : in  bit;
      din   : in  bit;
      chips : out bit_vector(1 downto 0)
    );
  end component bit_encoder;

  signal sync_count : natural range 0 to PREAMBLE := 0;
  signal payload    : bit;
begin
  sync : if long_sync : PREAMBLE >= 16 generate
    payload <= din when sync_count = PREAMBLE else '1';
  elsif short_sync : PREAMBLE > 0 generate
    payload <= din when sync_count = PREAMBLE else
               '1' when sync_count mod 2 = 0 else
               '0';
  else no_sync : generate
    payload <= din;
  end generate sync;

  process (clk) is
  begin
    if clk'event and clk = '1' and sync_count < PREAMBLE then
      sync_count <= sync_count + 1;
    end if;
  end process;

  coder : case CODE generate
    when plain : NRZ =>
      enc : component bit_encoder port map (clk, payload, chips);
    when toggled : NRZI =>
      enc : component bit_encoder port map (clk, payload, chips);
    when split_phase : MANCHESTER =>
      enc : component bit_encoder port map (clk => clk, din => payload, chips => chips);
  end generate coder;

  ready <= '1' when sync_count = PREAMBLE else '0';
end architecture rtl;

configuration line_codec_cfg of line_codec is
  for rtl
    for coder(plain)
      for enc : bit_encoder
        use entity work.bit_encoder(nrz);
      end for;
    end for;
    for coder(toggled)
      for enc : bit_encoder
        use entity work.bit_encoder(nrzi);
      end for;
    end for;
    for coder(split_phase)
      for enc : bit_encoder
        use entity work.bit_encoder(manchester);
      end for;
    end for;
    for sync(short_sync)
    end for;
  end for;
end configuration line_codec_cfg;
