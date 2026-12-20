entity cmp_swap is
  generic (
    type element_t;
    function less(a, b : element_t) return boolean;
    UP : boolean
  );
  port (
    a, b   : in  element_t;
    lo, hi : out element_t
  );
end entity cmp_swap;

architecture rtl of cmp_swap is
begin
  exchange : process (a, b) is
    variable swap : boolean;
  begin
    if UP then
      swap := less(b, a);
    else
      swap := less(a, b);
    end if;
    if swap then
      lo <= b;
      hi <= a;
    else
      lo <= a;
      hi <= b;
    end if;
  end process exchange;
end architecture rtl;

use work.packet_pkg.less_int;

entity bitonic_merge is
  generic (
    N  : positive;
    UP : boolean
  );
  port (
    din  : in  integer_vector(0 to N - 1);
    dout : out integer_vector(0 to N - 1)
  );
end entity bitonic_merge;

architecture recursive of bitonic_merge is
begin
  split : if N = 1 generate
    dout <= din;
  else halves : generate
    constant H : natural := N / 2;
    signal mid : integer_vector(0 to N - 1);
  begin
    cells : for i in 0 to H - 1 generate
      cell : entity work.cmp_swap
        generic map (element_t => integer, less => less_int, UP => UP)
        port map (a => din(i), b => din(i + H), lo => mid(i), hi => mid(i + H));
    end generate cells;

    lower : entity work.bitonic_merge
      generic map (N => H, UP => UP)
      port map (din => mid(0 to H - 1), dout => dout(0 to H - 1));

    upper : entity work.bitonic_merge
      generic map (N => H, UP => UP)
      port map (din => mid(H to N - 1), dout => dout(H to N - 1));
  end generate split;
end architecture recursive;

entity bitonic_sort is
  generic (
    N  : positive;
    UP : boolean := true
  );
  port (
    din  : in  integer_vector(0 to N - 1);
    dout : out integer_vector(0 to N - 1)
  );
end entity bitonic_sort;

architecture recursive of bitonic_sort is
  function is_power_of_two(n : positive) return boolean is
  begin
    return n = 1 or (n mod 2 = 0 and is_power_of_two(n / 2));
  end function;
begin
  assert is_power_of_two(N) report "bitonic network needs a power-of-two width" severity failure;

  split : if N = 1 generate
    dout <= din;
  else halves : generate
    constant H : natural := N / 2;
    signal half : integer_vector(0 to N - 1);
  begin
    first : entity work.bitonic_sort
      generic map (N => H, UP => true)
      port map (din => din(0 to H - 1), dout => half(0 to H - 1));

    second : entity work.bitonic_sort
      generic map (N => H, UP => false)
      port map (din => din(H to N - 1), dout => half(H to N - 1));

    merge : entity work.bitonic_merge
      generic map (N => N, UP => UP)
      port map (din => half, dout => dout);
  end generate split;
end architecture recursive;

use work.packet_pkg.all;

entity packet_network is
  generic (LOG2_N : natural);
  port (
    din  : in  packet_vector(0 to 2 ** LOG2_N - 1);
    dout : out packet_vector(0 to 2 ** LOG2_N - 1)
  );
end entity packet_network;

architecture iterative of packet_network is
  constant N      : positive := 2 ** LOG2_N;
  constant STAGES : natural := LOG2_N * (LOG2_N + 1) / 2;
  subtype lane_vector is packet_vector(0 to N - 1);
  type stage_array is array (0 to STAGES) of lane_vector;
  signal stage : stage_array;
begin
  stage(0) <= din;

  blocks : for kl in 1 to LOG2_N generate
    distances : for jl in kl - 1 downto 0 generate
      constant K    : positive := 2 ** kl;
      constant J    : positive := 2 ** jl;
      constant S_IN : natural  := kl * (kl - 1) / 2 + (kl - 1 - jl);
    begin
      lanes : for i in 0 to N - 1 generate
        pair : if (i / J) mod 2 = 0 generate
          cell : entity work.cmp_swap
            generic map (element_t => packet, less => higher_priority, UP => (i / K) mod 2 = 0)
            port map (
              a  => stage(S_IN)(i),
              b  => stage(S_IN)(i + J),
              lo => stage(S_IN + 1)(i),
              hi => stage(S_IN + 1)(i + J)
            );
        end generate pair;
      end generate lanes;
    end generate distances;
  end generate blocks;

  dout <= stage(STAGES);
end architecture iterative;
