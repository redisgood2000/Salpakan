use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/../../ai";
use Salpakan::AI qw(choose_move);

sub move {
    my (%values) = @_;
    return {
        from => [2, 2], to => [3, 2],
        capture_value => 0, position_value => 0,
        mobility_value => 0, tie_breaker => 0,
        %values,
    };
}

my $choice = choose_move({ protocol_version => 1, difficulty => 'normal', legal_moves => [
    move(position_value => 2),
    move(capture_value => 1),
]});
is($choice->{selected_index}, 1, 'prioritizes a capture');
is($choice->{protocol_version}, 1, 'returns protocol version');

my $empty = choose_move({ protocol_version => 1, legal_moves => [] });
ok(!defined $empty->{selected_index}, 'empty legal move list has no selection');

eval { choose_move({ protocol_version => 99, legal_moves => [] }) };
like($@, qr/unsupported protocol_version/, 'rejects unsupported protocol version');

eval { choose_move({ protocol_version => 1, legal_moves => [ 'not-a-move' ] }) };
like($@, qr/move must be a hash/, 'rejects malformed move candidate');

eval { choose_move({ protocol_version => 1, difficulty => 'impossible', legal_moves => [] }) };
like($@, qr/unsupported difficulty/, 'rejects unsupported difficulty');

eval { choose_move({ protocol_version => 1, legal_moves => [ move(to => [8, 0]) ] }) };
like($@, qr/to row is outside/, 'rejects out-of-board destination');

eval { choose_move({ protocol_version => 1, legal_moves => [ move(capture_value => 'NaN') ] }) };
like($@, qr/capture_value must be a finite number/, 'rejects non-finite heuristic values');

eval { choose_move({ protocol_version => 1, legal_moves => [ move(from => [1]) ] }) };
like($@, qr/from must be a two-element coordinate/, 'rejects malformed source coordinate');

done_testing();
