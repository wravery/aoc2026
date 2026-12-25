import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import aoc_qt

ApplicationWindow {
    id: root
    width: 1200
    height: 800
    minimumWidth: leftCol.implicitWidth + 320
    minimumHeight: leftCol.implicitHeight + 24
    visible: true
    title: qsTr("Advent of Code: %1").arg(grid.year)

    Backend {
        id: backend
    }

    RowLayout {
        id: mainLayout
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12

        ColumnLayout {
            id: leftCol
            Layout.alignment: Qt.AlignTop
            Layout.fillWidth: false

            DayOfWeekRow {
                id: dayOfWeek
                locale: grid.locale
                Layout.fillWidth: true
            }

            MonthGrid {
                id: grid
                year: 2026
                month: Calendar.December
                locale: Qt.locale("en_US")

                onClicked: date => {
                    let month = parseInt(date.toLocaleDateString(grid.locale, "M"));
                    switch (month) {
                    case 12:
                        break;
                    case 0:
                        console.error("Failed to extract month from:", date);
                    default:
                        return;
                    }

                    let day = parseInt(date.toLocaleDateString(grid.locale, "d"));
                    if (!day) {
                        console.error("Failed to extract day from:", date);
                    }
                    if (day >= 1 && day <= 25) {
                        backend.day = day;
                    }
                }

                Layout.fillWidth: true
                Layout.preferredWidth: dayOfWeek.implicitWidth

                delegate: Text {
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    opacity: model.month === Calendar.December && model.day <= 25 ? 1 : 0
                    text: model.day
                    color: dayOfWeek.palette.text
                    font.bold: model.day === backend.day

                    required property var model
                }
            }

            Text {
                text: qsTr("%1:").arg(backend.dateLabel)
                color: dayOfWeek.palette.text
            }

            RadioButton {
                checked: backend.part1
                text: qsTr("Part 1")

                onClicked: backend.part1 = true
            }

            RadioButton {
                checked: backend.part2
                text: qsTr("Part 2")

                onClicked: backend.part2 = true
            }
        }

        ColumnLayout {
            id: rightColumn
            Layout.fillHeight: true
            Layout.fillWidth: true

            ScrollView {
                Layout.fillHeight: true
                Layout.fillWidth: true
                clip: true

                TextArea {
                    id: editInput
                    text: backend.input
                    textFormat: TextEdit.PlainText
                    placeholderText: qsTr("Input...")
                    font.family: "Courier New"
                    font.italic: text.length === 0
                    selectByMouse: true
                    wrapMode: TextEdit.NoWrap
                    onTextChanged: {
                        if (backend.input !== text)
                            backend.input = text;
                    }
                }
            }

            RowLayout {
                id: outputRow
                Layout.fillWidth: true

                RoundButton {
                    id: solveButton
                    text: qsTr("Solve")
                    onClicked: backend.solve()
                }

                TextField {
                    id: editOutput
                    Layout.fillWidth: true
                    readOnly: true
                    text: backend.output
                    placeholderText: qsTr("Output...")
                    font.family: "Courier New"
                    font.italic: text.length === 0
                    selectByMouse: true
                }
            }
        }
    }
}
