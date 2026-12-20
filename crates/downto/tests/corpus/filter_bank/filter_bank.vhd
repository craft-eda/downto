library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.bank_pkg.all;

entity filter_bank is
  generic (
    BANDS     : positive     := 4;
    WIDTH     : positive     := 16;
    STYLE     : bank_style_t := fast;
    SATURATE  : boolean      := false;
    CLIP_BITS : natural      := 0;
    PERIOD    : string       := "2.5 ns"
  );
  port (
    clk : in  std_ulogic;
    x   : in  signed(WIDTH - 1 downto 0);
    y   : out sample_array(0 to BANDS - 1)(WIDTH - 1 downto 0)
  );
end entity filter_bank;

architecture structural of filter_bank is
  component section is
    generic (WIDTH : positive; SHIFT : natural);
    port (
      clk : in  std_ulogic;
      x   : in  signed(WIDTH - 1 downto 0);
      y   : out signed(WIDTH - 1 downto 0)
    );
  end component section;

  component bank_probe is
    generic (BANDS : positive);
    port (outputs : in sample_array);
  end component bank_probe;

  subtype band_vector is sample_array(open)(WIDTH - 1 downto 0);
  subtype band_word is band_vector'element;

  constant \sample-period\ : time    := time'value(PERIOD);
  constant \corner-shift\  : natural := shift_for(BANDS - 1);

  signal raw : band_vector(0 to BANDS - 1);
  signal top : band_word;
begin
  assert \sample-period\ > 0 ns and \corner-shift\ < WIDTH
    report "corner band shift exceeds sample width" severity failure;

  top <= raw(BANDS - 1);

  style_gen : case STYLE generate
    when fast_alt : fast =>
      band : for i in 0 to BANDS - 1 generate
        u : component section
          generic map (WIDTH => WIDTH, SHIFT => shift_for(i))
          port map (clk, x, raw(i));
      end generate band;
    when compact : small =>
      band : for i in 0 to BANDS - 1 generate
        for u : section use entity work.iir_section(direct);
      begin
        u : section
          generic map (WIDTH => WIDTH, SHIFT => shift_for(i))
          port map (clk => clk, x => x, y => raw(i));
      end generate band;
  end generate style_gen;

  limit : if sat : SATURATE generate
    clamp : for i in raw'range generate
      y(i) <= clamp_to(raw(i), WIDTH - 1);
    end generate clamp;
  elsif clip : CLIP_BITS > 0 generate
    constant KEEP : natural := WIDTH - CLIP_BITS;
  begin
    trim : for i in raw'range generate
      y(i) <= raw(i)(WIDTH - 1 downto CLIP_BITS) & (CLIP_BITS - 1 downto 0 => '0');
    end generate trim;
    assert KEEP > 0 report "clipping removes every bit" severity failure;
  else pass : generate
    y <= raw;
  end generate limit;

  probe : component bank_probe
    generic map (BANDS => BANDS)
    port map (outputs => raw);
end architecture structural;
