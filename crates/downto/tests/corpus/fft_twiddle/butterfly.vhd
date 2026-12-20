library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.fft_pkg.all;

entity butterfly is
  generic (
    DATA_BITS : positive     := 16;
    COEF_W    : positive     := 16;
    STYLE     : mult_style_t := four_mult;
    LATENCY   : natural      := 1
  );
  port (
    clk    : in  std_ulogic;
    a, b   : in  coef_t(re(DATA_BITS - 1 downto 0), im(DATA_BITS - 1 downto 0));
    w      : in  coef_t(re(COEF_W - 1 downto 0), im(COEF_W - 1 downto 0));
    sum    : out coef_t(re(DATA_BITS downto 0), im(DATA_BITS downto 0));
    diff   : out coef_t(re(DATA_BITS downto 0), im(DATA_BITS downto 0))
  );
end entity butterfly;

architecture rtl of butterfly is
  constant PROD_BITS : positive := DATA_BITS + COEF_W + 1;
  subtype prod_t is signed(PROD_BITS - 1 downto 0);
  signal wb_re, wb_im : prod_t;
  signal s_comb, d_comb : coef_t(re(DATA_BITS downto 0), im(DATA_BITS downto 0));

  function scale(p : prod_t) return signed is
  begin
    return resize(shift_right(p, COEF_W - 1), DATA_BITS + 1);
  end function;
begin
  mult : case STYLE generate
    when direct : four_mult =>
      wb_re <= resize(b.re * w.re, PROD_BITS) - resize(b.im * w.im, PROD_BITS);
      wb_im <= resize(b.re * w.im, PROD_BITS) + resize(b.im * w.re, PROD_BITS);
    when gauss : three_mult =>
      signal k1, k2, k3 : prod_t;
    begin
      k1 <= resize(w.re * (resize(b.re, DATA_BITS + 1) + b.im), PROD_BITS);
      k2 <= resize(b.re * (resize(w.im, COEF_W + 1) - w.re), PROD_BITS);
      k3 <= resize(b.im * (resize(w.re, COEF_W + 1) + w.im), PROD_BITS);
      wb_re <= k1 - k3;
      wb_im <= k1 + k2;
    end gauss;
  end generate mult;

  s_comb.re <= resize(a.re, DATA_BITS + 1) + scale(wb_re);
  s_comb.im <= resize(a.im, DATA_BITS + 1) + scale(wb_im);
  d_comb.re <= resize(a.re, DATA_BITS + 1) - scale(wb_re);
  d_comb.im <= resize(a.im, DATA_BITS + 1) - scale(wb_im);

  stage : if comb : LATENCY = 0 generate
    sum  <= s_comb;
    diff <= d_comb;
  elsif single : LATENCY = 1 generate
    process (clk) is
    begin
      if rising_edge(clk) then
        sum  <= s_comb;
        diff <= d_comb;
      end if;
    end process;
  else deep : generate
    type pipe_t is array (1 to LATENCY) of coef_t(re(DATA_BITS downto 0), im(DATA_BITS downto 0));
    signal s_pipe, d_pipe : pipe_t;
  begin
    process (clk) is
    begin
      if rising_edge(clk) then
        s_pipe <= s_comb & s_pipe(1 to LATENCY - 1);
        d_pipe <= d_comb & d_pipe(1 to LATENCY - 1);
      end if;
    end process;
    sum  <= s_pipe(LATENCY);
    diff <= d_pipe(LATENCY);
  end deep;
  end generate stage;
end architecture rtl;
