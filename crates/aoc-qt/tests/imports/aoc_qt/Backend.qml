import QtQml

QtObject {
    objectName: "backend"
    property int day: 1
    property string dateLabel: "December 1st"
    property bool part1: true
    property bool part2: false
    property string input: ""
    property string output: ""

    function solve() {
        output = input;
    }
}
