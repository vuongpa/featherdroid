on run argv
	set bodyText to item 1 of argv
	set iconPath to item 2 of argv
	set buttonNames to {"Quit", "Read licenses", "Accept"}
	activate
	try
		set dialogResult to display dialog bodyText with title "Featherdroid" buttons buttonNames default button "Read licenses" with icon (POSIX file iconPath as alias)
	on error
		set dialogResult to display dialog bodyText with title "Featherdroid" buttons buttonNames default button "Read licenses"
	end try
	return button returned of dialogResult
end run
