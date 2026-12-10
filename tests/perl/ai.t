use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/../../ai";
use Salpakan::AI qw(choose_move);

my $choice = choose_move({ protocol_version => 1, legal_moves => [
    { capture_value => 0, position_value => 2, mobility_value => 0, tie_breaker => 0 },
    { capture_value => 1, position_value => 0, mobility_value => 0, tie_breaker => 0 },
]});
is($choice->{selected_index}, 1, 'prioritizes a capture');
is($choice->{protocol_version}, 1, 'returns protocol version');

my $empty = choose_move({ protocol_version => 1, legal_moves => [] });
ok(!defined $empty->{selected_index}, 'empty legal move list has no selection');

eval { choose_move({ protocol_version => 99, legal_moves => [] }) };
like($@, qr/unsupported protocol_version/, 'rejects unsupported protocol version');

eval { choose_move({ protocol_version => 1, legal_moves => [ 'not-a-move' ] }) };
like($@, qr/move must be a hash/, 'rejects malformed move candidate');

done_testing();
