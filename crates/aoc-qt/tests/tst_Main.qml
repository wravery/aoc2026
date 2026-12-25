import QtQuick
import QtQuick.Controls
import QtTest
import "../src" as App

TestCase {
    name: "Main"
    when: windowShown

    Component {
        id: appComponent
        App.Main {}
    }

    Component {
        id: formattedTextComponent
        TextEdit {
            textFormat: TextEdit.RichText
            text: "<b><i>formatted input</i></b>"
        }
    }

    property var app
    property var input
    property var output
    property var solve
    property var backend

    FontMetrics {
        id: inputMetrics
        font: input ? input.font : Qt.application.font
    }

    FontMetrics {
        id: outputMetrics
        font: output ? output.font : Qt.application.font
    }

    function controlWith(item, property, value) {
        if (item[property] === value)
            return item;
        for (let child of item.children || []) {
            let result = controlWith(child, property, value);
            if (result)
                return result;
        }
        return null;
    }

    function init() {
        app = appComponent.createObject(null);
        verify(app !== null);
        input = controlWith(app.contentItem, "placeholderText", "Input...");
        output = controlWith(app.contentItem, "placeholderText", "Output...");
        solve = controlWith(app.contentItem, "text", "Solve");
        backend = findChild(app, "backend");
        verify(input !== null && output !== null && solve !== null && backend !== null);
        wait(50);
    }

    function cleanup() {
        app.destroy();
    }

    function test_plainTextAndSolverInput() {
        compare(input.text, "");
        compare(output.text, "");
        verify(input.font.italic);
        verify(output.font.italic);
        compare(input.textFormat, TextEdit.PlainText);

        const puzzle = "<b>literal text</b>\n123\n456";
        input.insert(0, puzzle);
        compare(input.text, puzzle);
        compare(backend.input, puzzle);
        verify(!input.font.italic);
        compare(inputMetrics.advanceWidth("iii"), inputMetrics.advanceWidth("WWW"));
        mouseClick(solve);
        compare(output.text, puzzle);
        verify(!output.font.italic);
        compare(outputMetrics.advanceWidth("iii"), outputMetrics.advanceWidth("WWW"));
    }

    function test_outputSelectionAndCopy() {
        backend.output = "<b>12345</b>";
        compare(output.text, backend.output);
        output.selectAll();
        compare(output.selectedText, backend.output);
        output.copy();
        input.paste();
        compare(input.text, backend.output);
        compare(backend.input, backend.output);
        verify(output.readOnly);
        output.forceActiveFocus();
        keyClick(Qt.Key_X);
        compare(output.text, backend.output);
    }

    function test_formattedPasteIsPlainText() {
        const source = createTemporaryObject(formattedTextComponent, this);
        verify(source !== null);
        source.selectAll();
        source.copy();
        input.paste();
        compare(input.text, "formatted input");
        compare(backend.input, "formatted input");
        verify(!input.font.italic);
    }

    function test_backendUpdatesAndClearing() {
        input.insert(0, "123");
        backend.input = "456";
        compare(input.text, "456");
        backend.output = "789";
        compare(output.text, "789");
        backend.input = "";
        backend.output = "";
        compare(input.text, "");
        compare(output.text, "");
        verify(input.font.italic);
        verify(output.font.italic);
    }

    function test_twoPaneLayout_data() {
        return [
            { tag: "initial", width: 1200, height: 800 },
            { tag: "compact", width: 650, height: 450 },
            { tag: "expanded", width: 1500, height: 1000 }
        ];
    }

    function test_twoPaneLayout(data) {
        const part1 = controlWith(app.contentItem, "text", "Part 1");
        const sidebar = part1.parent;
        const sidebarWidth = sidebar.width;
        app.width = data.width;
        app.height = data.height;
        wait(50);
        compare(sidebar.width, sidebarWidth);
        const inputPosition = input.mapToItem(app.contentItem, 0, 0);
        const outputPosition = output.mapToItem(app.contentItem, 0, 0);
        const solvePosition = solve.mapToItem(app.contentItem, 0, 0);
        verify(inputPosition.x >= sidebar.x + sidebar.width);
        verify(input.width >= 250);
        verify(input.height > 200);
        verify(outputPosition.y >= inputPosition.y + input.height);
        verify(outputPosition.x >= solvePosition.x + solve.width);
        verify(Math.abs(outputPosition.y + output.height / 2
                        - solvePosition.y - solve.height / 2) < 1);
        verify(Math.abs(app.height - solvePosition.y - solve.height - 12) < 1);
    }
}
