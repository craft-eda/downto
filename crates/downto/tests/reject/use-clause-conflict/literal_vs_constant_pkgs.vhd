package link_states is
  type link_t is (DOWN, TRAINING, UP);
end package link_states;

package link_limits is
  constant UP   : natural := 3;
  constant DOWN : natural := 0;
  constant RETRIES : positive := 5;
end package link_limits;
